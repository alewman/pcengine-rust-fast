// SPDX-License-Identifier: MIT
//! The fork: waiting loops moved through in closed form, every bus cycle the same.
//!
//! A program waiting for its VBlank handler spins in a few instructions that only read (R-Type:
//! `lda $xx; beq`, a third of the CPU's clocks). A processor step is a function of the
//! processor's state, of the values its reads return and of its interrupt inputs. So if, at a
//! boundary, the whole processor state is what it was one iteration earlier, every read of the
//! next iteration returns what it returned then, and no input changes, the next iteration is the
//! same: the same instructions, the same bus cycles at the same offsets, the same end state.
//! Only the clock moves. docs/wait-skip.md has the argument, the conditions and the numbers.
//!
//! This module is in two halves:
//!
//! - [`Recogniser`] is board- and processor-independent: it is handed, at each instruction
//!   boundary, the processor's state (any `Copy + Eq` value that is the whole of it but the
//!   clock) and the bus cycles made since the last boundary, and it finds an iteration of up to
//!   [`MAX_LEN`] instructions repeated twice with identical states and identical cycles, of
//!   reads and idle cycles only. Another board reuses it as it is.
//! - `System::run_frame`'s use of it (below) is this board's: which reads it vouches for,
//!   when the next input can change (the event horizon), and the taps.

use huc6280::CpuState;

use crate::system::System;

/// The longest iteration learned, in instructions.
pub const MAX_LEN: usize = 8;
/// The most bus cycles an iteration may make.
pub const MAX_CYCLES: usize = 48;

/// One bus cycle as the gate's tap records it: kind 0 read, 1 write, 2 idle (address and value
/// 0), and its end time.
pub type Cycle = (u8, u32, u8, i64);

/// One iteration: the state at its head (and at its end), its bus cycles with their times
/// relative to the head's clock, and its length in clocks.
#[derive(Clone, Debug)]
pub struct Template<S> {
    pub state: S,
    pub head_pc: u16,
    pub instructions: usize,
    pub clocks: i64,
    /// The board's `opcode` at the head (the iteration's last instruction's): a head reached
    /// any other way (an RTI into it) leaves the CPU's last opcode another one.
    pub last_opcode: u8,
    /// (kind, address, value, end time after the head)
    pub cycles: Vec<Cycle>,
}

/// Finds a repeated iteration in a run of boundaries.
pub struct Recogniser<S> {
    /// (state, pc, clock, index of the first cycle after this boundary)
    marks: Vec<(S, u16, i64, usize)>,
    cycles: Vec<Cycle>,
}

impl<S: Copy + Eq> Default for Recogniser<S> {
    fn default() -> Self {
        Recogniser {
            marks: Vec::with_capacity(3 * MAX_LEN + 1),
            cycles: Vec::with_capacity(3 * MAX_CYCLES),
        }
    }
}

impl<S: Copy + Eq> Recogniser<S> {
    /// Start at a boundary.
    pub fn begin(&mut self, state: S, pc: u16, clock: i64) {
        self.marks.clear();
        self.cycles.clear();
        self.marks.push((state, pc, clock, 0));
    }

    /// The bus cycles the last instruction made.
    pub fn cycles(&mut self, made: &[Cycle]) {
        self.cycles.extend_from_slice(made);
    }

    /// The next boundary. Returns an iteration that ends here and repeats the one before it
    /// exactly, made of reads that `vouched` accepts and of idle cycles; `None` meanwhile.
    pub fn boundary(
        &mut self,
        state: S,
        pc: u16,
        clock: i64,
        vouched: impl Fn(u32) -> bool,
    ) -> Option<Template<S>> {
        self.marks.push((state, pc, clock, self.cycles.len()));
        let n = self.marks.len() - 1;
        for len in 1..=MAX_LEN.min(n / 2) {
            let (s1, _, c1, i1) = self.marks[n - len];
            let (s0, _, c0, i0) = self.marks[n - 2 * len];
            if s1 != state || s0 != state || clock - c1 != c1 - c0 {
                continue;
            }
            let i2 = self.cycles.len();
            if i2 - i1 != i1 - i0 || i2 - i1 > MAX_CYCLES {
                continue;
            }
            let first = &self.cycles[i0..i1];
            let second = &self.cycles[i1..i2];
            let same = first
                .iter()
                .zip(second)
                .all(|(a, b)| a.0 == b.0 && a.1 == b.1 && a.2 == b.2 && a.3 - c0 == b.3 - c1);
            if !same {
                continue;
            }
            let pure = second.iter().all(|&(kind, address, _, _)| match kind {
                0 => vouched(address),
                2 => true,
                _ => false,
            });
            if !pure {
                return None;
            }
            return Some(Template {
                state,
                head_pc: pc,
                instructions: len,
                clocks: clock - c1,
                last_opcode: 0,
                cycles: second
                    .iter()
                    .map(|&(k, a, v, t)| (k, a, v, t - c1))
                    .collect(),
            });
        }
        None
    }

    /// Whether the run is longer than any iteration could need.
    pub fn exhausted(&self) -> bool {
        self.marks.len() > 3 * MAX_LEN
    }
}

/// The board's side: the template it holds, and the back-off that keeps a failed search cheap.
pub struct WaitSkip {
    pub(crate) enabled: bool,
    /// An event was handled (`Board::advance_events`): the horizon moved, so a skip may be
    /// possible again.
    pub(crate) due: bool,
    pub(crate) template: Option<Template<CpuState>>,
    pub(crate) recogniser: Recogniser<CpuState>,
    /// Events to let pass before searching again, and the next back-off.
    cooldown: u32,
    backoff: u32,
    /// Counts, for the measurement tools: skips made, iterations skipped, searches.
    pub skips: u64,
    pub iterations: u64,
    pub searches: u64,
}

impl Default for WaitSkip {
    fn default() -> Self {
        WaitSkip {
            enabled: true,
            due: false,
            template: None,
            recogniser: Recogniser::default(),
            cooldown: 0,
            backoff: 1,
            skips: 0,
            iterations: 0,
            searches: 0,
        }
    }
}

const MAX_BACKOFF: u32 = 64;

impl System {
    /// Called by `run_frame` after a step that handled an event. Moves the CPU through whole
    /// iterations of a waiting loop up to the last one that ends before the event horizon,
    /// exactly as stepping them would; or learns the loop; or does nothing.
    #[inline(never)]
    pub(crate) fn wait_skip(&mut self, frame: i64) {
        self.cpu.bus.ws.due = false;
        if self.frame() != frame || !self.cpu.bus.wait_skip_possible() {
            return;
        }
        // with a template: walk to its head (at most one iteration), then skip
        if let Some(head) = self
            .cpu
            .bus
            .ws
            .template
            .as_ref()
            .map(|t| (t.head_pc, t.instructions))
        {
            let (head_pc, instructions) = head;
            for _ in 0..instructions {
                if self.cpu.pc == head_pc {
                    break;
                }
                self.cpu.step();
                if self.frame() != frame || self.cpu.bus.ws.due {
                    return;
                }
            }
            if self.cpu.pc == head_pc {
                let state = self.cpu.capture_state();
                if self.cpu.bus.ws.template.as_ref().unwrap().state == state {
                    self.skip_iterations();
                    return;
                }
            }
        }
        let ws = &mut self.cpu.bus.ws;
        if ws.cooldown > 0 {
            ws.cooldown -= 1;
            return;
        }
        self.search(frame);
    }

    /// Step with the taps on until an iteration repeats, then skip; back off if none does.
    fn search(&mut self, frame: i64) {
        let board = &mut self.cpu.bus;
        board.ws.searches += 1;
        let host_detail = board.bus_detail.take();
        board.bus_detail = Some(Vec::with_capacity(16));
        let mut recogniser = std::mem::take(&mut board.ws.recogniser);
        recogniser.begin(self.cpu.capture_state(), self.cpu.pc, self.cpu.bus.mclk);
        let mut found = None;
        let mut seen = 0;
        while !recogniser.exhausted() {
            self.cpu.step();
            let made = self.cpu.bus.bus_detail.as_ref().unwrap();
            recogniser.cycles(&made[seen..]);
            seen = made.len();
            if self.frame() != frame || self.cpu.bus.ws.due || self.cpu.bus.unsettled {
                break;
            }
            let state = self.cpu.capture_state();
            let board = &self.cpu.bus;
            if let Some(mut template) =
                recogniser.boundary(state, self.cpu.pc, board.mclk, |a| board.vouched(a))
            {
                template.last_opcode = board.opcode;
                found = Some(template);
                break;
            }
        }
        // the cycles made go to the host's tap, as they would have
        let board = &mut self.cpu.bus;
        let mine = board.bus_detail.take().unwrap();
        board.bus_detail = host_detail;
        if let Some(host) = board.bus_detail.as_mut() {
            host.extend_from_slice(&mine);
        }
        board.ws.recogniser = recogniser;
        match found {
            Some(template) => {
                board.ws.template = Some(template);
                board.ws.backoff = 1;
                self.skip_iterations();
            }
            None => {
                let ws = &mut board.ws;
                ws.cooldown = ws.backoff;
                ws.backoff = (ws.backoff * 2).min(MAX_BACKOFF);
            }
        }
    }

    /// At the template's head with its state: check the reads still return what they did,
    /// then move the clock through every whole iteration that ends before the horizon.
    fn skip_iterations(&mut self) {
        let board = &mut self.cpu.bus;
        let template = board.ws.template.take().unwrap();
        let ok = board.wait_skip_possible()
            && board.opcode == template.last_opcode
            && template
                .cycles
                .iter()
                .all(|&(kind, address, value, _)| kind != 0 || board.peek(address) == Some(value));
        if ok {
            // every cycle of the last iteration skipped must end before `wake`
            let room = board.wake - 1 - board.mclk;
            let count = if room > 0 { room / template.clocks } else { 0 };
            if count > 0 {
                board.replay(&template, count);
                board.ws.skips += 1;
                board.ws.iterations += count as u64;
            }
        }
        board.ws.template = Some(template);
    }
}
