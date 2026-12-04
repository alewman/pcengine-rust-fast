// SPDX-License-Identifier: MIT
//! The wait skip's whole-state check: one case run twice in lockstep, with the skip and without
//! it, the snapshot's bytes, the CPU's state and the clock compared at the end of every frame.
//!
//!     pce-skipcheck IMAGE [--frames N] [options of trace::Setup]
//!
//! Prints the frames checked and the skips made; exits 1 at the first frame that differs. The
//! lockstep gate compares the bus cycles (with its taps on, which the skip replays); this compares
//! what the taps do not show, with the taps off, as a player runs.

use pcengine_rust::state::save_snapshot;
use pcengine_rust::trace::Setup;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let setup = match Setup::parse(&args) {
        Ok(setup) => setup,
        Err(error) => {
            eprintln!("pce-skipcheck: {error}");
            std::process::exit(2);
        }
    };
    let build = |skip: bool| {
        let mut system = setup.build().expect("a board");
        system.board_mut().set_wait_skip(skip);
        system
    };
    let (mut on, mut off) = (build(true), build(false));
    for frame in 0..setup.frames {
        setup.apply_presses(&mut on);
        setup.apply_presses(&mut off);
        on.run_frame();
        off.run_frame();
        let same = on.board().mclk == off.board().mclk
            && on.cpu.capture_state() == off.cpu.capture_state()
            && on.board_mut().take_audio() == off.board_mut().take_audio()
            && on
                .board()
                .capture
                .last_frame
                .as_ref()
                .map(|f| (&f.rows, &f.dividers))
                == off
                    .board()
                    .capture
                    .last_frame
                    .as_ref()
                    .map(|f| (&f.rows, &f.dividers))
            && save_snapshot(&on) == save_snapshot(&off);
        if !same {
            println!("DIFFERS at the end of frame {frame}");
            std::process::exit(1);
        }
    }
    let (skips, iterations, searches) = on.board().wait_skip_counts();
    println!(
        "identical: {} frames, {skips} skips of {iterations} iterations, {searches} searches",
        setup.frames
    );
}
