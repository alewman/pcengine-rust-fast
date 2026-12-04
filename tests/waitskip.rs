// SPDX-License-Identifier: MIT
//! The speed fork's wait skip (src/waitskip.rs): a run with it is the run without it, state and
//! bus cycles, and the recogniser takes only what it may.

use pcengine_rust::board::{Board, BoardOptions};
use pcengine_rust::cards::RomCard;
use pcengine_rust::pads::Pad2;
use pcengine_rust::state::save_snapshot;
use pcengine_rust::system::System;
use pcengine_rust::waitskip::Recogniser;

/// A card that turns the display, the VDC's VBlank interrupt and the timer on, then waits for a
/// flag its VBlank handler sets (`LDA $01; BEQ`), clears it, counts, and waits again. The timer's
/// handler counts too and returns into the waiting loop.
fn program() -> Vec<u8> {
    let code: &[u8] = &[
        0x78, 0xD4, // $E000: SEI; CSH
        0xA9, 0xFF, 0x53, 0x01, // LDA #$FF; TAM #$01: the hardware page at $0000
        0xA9, 0xF8, 0x53, 0x02, // LDA #$F8; TAM #$02: work RAM at $2000 (the zero page)
        0xA2, 0xFF, 0x9A, // LDX #$FF; TXS
        0x03, 0x0B, 0x13, 0x1F, 0x23, 0x00, // HDR: 256 dots
        0x03, 0x0C, 0x13, 0x02, 0x23, 0x0F, // VPR: VSW 2, VDS 15
        0x03, 0x0D, 0x13, 0xEF, 0x23, 0x00, // VDW: 240 lines
        0x03, 0x05, 0x13, 0xC8, 0x23, 0x00, // CR: background, sprites, the VBlank interrupt
        0xA9, 0x03, 0x8D, 0x00, 0x0C, // LDA #$03; STA $0C00: the timer's latch
        0xA9, 0x01, 0x8D, 0x01, 0x0C, // LDA #$01; STA $0C01: the timer runs
        0x9C, 0x02, 0x14, // STZ $1402: every interrupt enabled
        0x58, // CLI
        0xA5, 0x01, 0xF0, 0xFC, // $E033: LDA $01; BEQ $E033: the wait
        0x64, 0x01, 0xE6, 0x04, // STZ $01; INC $04
        0x4C, 0x33, 0xE0, // JMP $E033
        0x48, 0xAD, 0x00, 0x00, 0xA9, 0x01, 0x85, 0x01, 0x68,
        0x40, // $E03E: VBlank: ack, flag
        0x8D, 0x03, 0x14, 0xE6, 0x03, 0x40, // $E048: timer: ack, count
        0x40, // $E04E: RTI
    ];
    assert_eq!(code.len(), 0x4F);
    let mut data = vec![0xEA; 0x2000];
    data[..code.len()].copy_from_slice(code);
    for (vector, at) in [
        (0x1FF6, 0xE04E),
        (0x1FF8, 0xE03E),
        (0x1FFA, 0xE048),
        (0x1FFC, 0xE04E),
        (0x1FFE, 0xE000),
    ] {
        data[vector] = (at & 0xFF) as u8;
        data[vector + 1] = (at >> 8) as u8;
    }
    data
}

fn system(skip: bool, tapped: bool) -> System {
    let mut system = System::new(
        Board::new(BoardOptions {
            card: Some(Box::new(RomCard::new(&program()).unwrap())),
            pad: Some(Box::new(Pad2::new())),
            ..BoardOptions::default()
        })
        .unwrap(),
    );
    system.board_mut().set_wait_skip(skip);
    if tapped {
        system.board_mut().bus_log = Some(Vec::new());
    }
    system
}

#[test]
fn a_run_with_the_skip_is_the_run_without_it() {
    for tapped in [false, true] {
        let mut on = system(true, tapped);
        let mut off = system(false, tapped);
        for frame in 0..120 {
            on.run_frame();
            off.run_frame();
            assert_eq!(
                on.board().mclk,
                off.board().mclk,
                "frame {frame}: the clock"
            );
            assert_eq!(
                on.cpu.capture_state(),
                off.cpu.capture_state(),
                "frame {frame}: the CPU"
            );
            assert!(
                save_snapshot(&on) == save_snapshot(&off),
                "frame {frame}: the snapshot"
            );
            if tapped {
                let (a, b) = (
                    on.board_mut().bus_log.take(),
                    off.board_mut().bus_log.take(),
                );
                assert!(a == b, "frame {frame}: the bus cycles");
                on.board_mut().bus_log = Some(Vec::new());
                off.board_mut().bus_log = Some(Vec::new());
            }
        }
        let (skips, iterations, _) = on.board().wait_skip_counts();
        assert!(
            skips > 1000 && iterations > 10 * skips,
            "skips {skips}, iterations {iterations}"
        );
        assert_eq!(off.board().wait_skip_counts().0, 0);
        // the program ran: frames counted by the VBlank handler, timer interrupts taken
        let ram = &on.board().ram.data;
        assert!(
            ram[4] >= 100 && ram[3] > 0,
            "frames {} timer {}",
            ram[4],
            ram[3]
        );
    }
}

type Cycle = (u8, u32, u8, i64);

fn feed(
    recogniser: &mut Recogniser<u8>,
    iterations: &[(u8, u16, Vec<Cycle>)],
    vouched: impl Fn(u32) -> bool,
) -> Option<usize> {
    let mut clock = 0;
    recogniser.begin(0, 0, clock);
    for (i, (state, pc, cycles)) in iterations.iter().enumerate() {
        let shifted: Vec<Cycle> = cycles
            .iter()
            .map(|&(k, a, v, t)| (k, a, v, t + clock))
            .collect();
        recogniser.cycles(&shifted);
        clock += cycles.last().map_or(0, |c| c.3);
        if let Some(template) = recogniser.boundary(*state, *pc, clock, &vouched) {
            assert_eq!(
                (
                    template.instructions,
                    template.clocks,
                    template.cycles.len()
                ),
                (2, 21, 7)
            );
            return Some(i);
        }
    }
    None
}

#[test]
fn the_recogniser_takes_two_identical_iterations_of_reads_only() {
    let read = |address| {
        vec![
            (0u8, 0xE033u32, 0xA5u8, 3i64),
            (0, 0xE034, 0x01, 6),
            (0, address, 0x00, 9),
        ]
    };
    let lda = (1u8, 0xE035u16, read(0x1F_0001));
    let beq = |cycles: Vec<Cycle>| (0u8, 0xE033u16, cycles);
    let branch = vec![
        (0u8, 0xE035u32, 0xF0u8, 3i64),
        (0, 0xE036, 0xFC, 6),
        (2, 0, 0, 9),
        (2, 0, 0, 12),
    ];
    let mut r = Recogniser::default();
    let loop_ = vec![
        lda.clone(),
        beq(branch.clone()),
        lda.clone(),
        beq(branch.clone()),
    ];
    // the head's state at boundaries 0, 2 and 4: found at the fourth instruction
    assert_eq!(feed(&mut r, &loop_, |_| true), Some(3));
    // the same with a read the board does not vouch for: refused
    assert_eq!(feed(&mut r, &loop_, |a| a != 0x1F_0001), None);
    // a write inside: refused
    let mut writes = branch.clone();
    writes[2] = (1, 0x1F_0002, 0x00, 9);
    let loop_ = vec![lda.clone(), beq(writes.clone()), lda.clone(), beq(writes)];
    assert_eq!(feed(&mut r, &loop_, |_| true), None);
    // a read returning another value the second time: not the same iteration
    let other = (
        1u8,
        0xE035u16,
        vec![
            (0u8, 0xE033u32, 0xA5u8, 3i64),
            (0, 0xE034, 0x01, 6),
            (0, 0x1F_0001, 0x07, 9),
        ],
    );
    let loop_ = vec![lda.clone(), beq(branch.clone()), other, beq(branch)];
    assert_eq!(feed(&mut r, &loop_, |_| true), None);
}
