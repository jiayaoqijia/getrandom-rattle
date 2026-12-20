// Copyright 2026 The getrandom-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times `fill`, `u32` and `u64`. Nearly all of the time is the kernel's. This file also compiles against the Rust
// crate `getrandom`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

// `best` is the time of all rounds together.
fn report(name: &str, size: &str, best: u64, len: usize, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    let speed = (len * rounds) as u64 * 1000 / best;
    println!("{:<6} {:<9} {:>10}.{} ns {:>6} MB/s", name, size, tenths / 10, tenths % 10, speed);
}

const RUNS: usize = 9;

fn fill(size: &str, len: usize, rounds: usize) {
    let mut buffer: Vec<u8> = Vec::new();
    buffer.resize(len, 0);
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(getrandom::fill(black_box(&mut buffer)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("fill", size, best, len, rounds);
}

pub fn all() {
    fill("16 bytes", 16, 200000);
    fill("32 bytes", 32, 200000);
    fill("256 bytes", 256, 200000);
    fill("4 KiB", 4096, 20000);
    fill("64 KiB", 65536, 2000);
    fill("1 MiB", 1048576, 100);

    let rounds = 200000;
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(getrandom::u32());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("u32", "", best, 4, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(getrandom::u64());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("u64", "", best, 8, rounds);
}
