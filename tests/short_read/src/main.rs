// Copyright 2026 The getrandom-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// A real short read. Linux gives at most 2,147,479,552 bytes in one call, which is 0x7ffff000. So a buffer of
// 4,096 bytes more can't be filled by one call, and `fill` has to go on after a short read. The test passes if the
// bytes beyond the first call's limit were written too. It needs 2 GiB of memory and takes some seconds.
//
// It can't show an interrupted call or an error: Linux gives those only before its pool is seeded, or to a caller
// that a filter refuses. The proof covers them, and no test here does.

const LIMIT: usize = 0x7fff_f000;
const BEYOND: usize = 4096;

fn main() {
    let mut buffer = vec![0u8; LIMIT + BEYOND];
    let result = getrandom::fill(&mut buffer);
    let filled = result == Ok(());
    // 4,096 zeros have a chance of 2^-32768.
    let tail_written = buffer[LIMIT..].iter().any(|&byte| byte != 0);
    let head_written = buffer[..BEYOND].iter().any(|&byte| byte != 0);
    let mut passed = 0;
    let mut failed = 0;
    for (name, holds) in [
        ("fill returns Ok", filled),
        ("the start is written", head_written),
        ("the bytes after the first call's limit are written", tail_written),
    ] {
        if holds {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: {}", name);
        }
    }
    println!("short_read: {} passed, {} failed", passed, failed);
    if failed != 0 {
        std::process::exit(1);
    }
}
