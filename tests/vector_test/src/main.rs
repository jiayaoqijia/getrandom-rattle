// Copyright 2026 The getrandom-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Two kinds of test, kept apart in what they print.
//
// 1. The error type, against the file named on the command line, which tests/oracle wrote with the Rust crate. The
//    first lines of tests/oracle say how to read it.
// 2. Sanity checks of `fill`, `u32` and `u64`. They call the kernel, so no file can hold their answers. They show
//    that the calls succeed and that every byte is written. The two statistical checks are weak on purpose: a
//    counter would pass them. They are no evidence that the bytes are random or hard to guess.

use getrandom::Error;

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

// What this library gives for a case of the oracle.
fn answer(kind: u8, n: u16) -> (usize, usize) {
    let error = if kind == b'k' {
        match n {
            0 => Error::UNSUPPORTED,
            1 => Error::ERRNO_NOT_POSITIVE,
            _ => Error::UNEXPECTED,
        }
    } else {
        Error::new_custom(n)
    };
    let number = match error.raw_os_error() {
        Some(number) => number as usize,
        None => 0,
    };
    let others = [
        Error::UNSUPPORTED,
        Error::ERRNO_NOT_POSITIVE,
        Error::UNEXPECTED,
        Error::new_custom(0),
        Error::new_custom(n),
        Error::new_custom(n ^ 1),
    ];
    let mut same = 0;
    let mut bit = 0;
    while bit < 6 {
        if error == others[bit] {
            same |= 1 << bit;
        }
        bit += 1;
    }
    (number, same)
}

struct Count {
    passed: usize,
    failed: usize,
}

impl Count {
    fn check(&mut self, name: &str, holds: bool) {
        if holds {
            self.passed += 1;
        } else {
            self.failed += 1;
            println!("wrong: {}", name);
        }
    }
}

const PATTERN: u8 = 0xaa;

// Every size from 0 to 512 is filled without an error.
fn every_size() -> bool {
    let mut buffer = [PATTERN; 512];
    let mut size = 0;
    while size <= 512 {
        if getrandom::fill(&mut buffer[..size]) != Ok(()) {
            return false;
        }
        size += 1;
    }
    true
}

// In 64 fills of `size` bytes, each byte of the buffer differs from the pattern at least once. A byte that `fill`
// never wrote would fail this. One that is written keeps the pattern 64 times with a chance of 2^-512.
fn every_byte_is_written(size: usize) -> bool {
    let mut changed = vec![false; size];
    let mut round = 0;
    while round < 64 {
        let mut buffer = vec![PATTERN; size];
        if getrandom::fill(&mut buffer) != Ok(()) {
            return false;
        }
        let mut i = 0;
        while i < size {
            if buffer[i] != PATTERN {
                changed[i] = true;
            }
            i += 1;
        }
        round += 1;
    }
    changed.iter().all(|&it| it)
}

// The bytes around the slice stay as they were.
fn nothing_else_is_written() -> bool {
    let mut buffer = [PATTERN; 96];
    if getrandom::fill(&mut buffer[32..64]) != Ok(()) {
        return false;
    }
    buffer[..32].iter().all(|&byte| byte == PATTERN) && buffer[64..].iter().all(|&byte| byte == PATTERN)
}

// Two fills of 32 bytes differ. Equal ones have a chance of 2^-256 if the kernel does its part.
fn two_fills_differ() -> bool {
    let mut first = [0u8; 32];
    let mut second = [0u8; 32];
    getrandom::fill(&mut first) == Ok(()) && getrandom::fill(&mut second) == Ok(()) && first != second
}

// Of 16 numbers, not all are equal, and each of their bytes is not 0 at least once.
fn numbers_vary_32() -> bool {
    let mut seen_or: u32 = 0;
    let mut first: u32 = 0;
    let mut varies = false;
    let mut round = 0;
    while round < 16 {
        let value = match getrandom::u32() {
            Ok(value) => value,
            Err(_) => return false,
        };
        if round == 0 {
            first = value;
        } else if value != first {
            varies = true;
        }
        seen_or |= value;
        round += 1;
    }
    varies && seen_or.to_le_bytes().iter().all(|&byte| byte != 0)
}

fn numbers_vary_64() -> bool {
    let mut seen_or: u64 = 0;
    let mut first: u64 = 0;
    let mut varies = false;
    let mut round = 0;
    while round < 16 {
        let value = match getrandom::u64() {
            Ok(value) => value,
            Err(_) => return false,
        };
        if round == 0 {
            first = value;
        } else if value != first {
            varies = true;
        }
        seen_or |= value;
        round += 1;
    }
    varies && seen_or.to_le_bytes().iter().all(|&byte| byte != 0)
}

const SAMPLE: usize = 1 << 20;

// Of the 8,388,608 bits in 1 MiB, the ones number half of them, give or take 8,688. That is six standard
// deviations, so fair bits fail this about twice in a thousand million runs.
fn bits_are_balanced(sample: &[u8]) -> bool {
    let mut ones: u64 = 0;
    for &byte in sample {
        ones += byte.count_ones() as u64;
    }
    let half = (SAMPLE * 4) as u64;
    ones + 8688 >= half && ones <= half + 8688
}

// Each of the 256 values of a byte is found 4,096 times in 1 MiB, give or take 512. That is eight standard
// deviations.
fn values_are_balanced(sample: &[u8]) -> bool {
    let mut counts = [0u32; 256];
    for &byte in sample {
        counts[byte as usize] += 1;
    }
    counts.iter().all(|&count| count >= 4096 - 512 && count <= 4096 + 512)
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };

    let mut errors = Count { passed: 0, failed: 0 };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (n, next) = number(&data, from + 2);
        let (raw, next) = number(&data, next);
        let (same, next) = number(&data, next);
        if answer(kind, n as u16) == (raw, same) {
            errors.passed += 1;
        } else {
            errors.failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = next;
    }
    println!("error codes, against the Rust crate: {} passed, {} failed", errors.passed, errors.failed);

    let mut sanity = Count { passed: 0, failed: 0 };
    sanity.check("an empty buffer", getrandom::fill(&mut []) == Ok(()));
    sanity.check("every size from 0 to 512", every_size());
    sanity.check("every byte of 1 is written", every_byte_is_written(1));
    sanity.check("every byte of 7 is written", every_byte_is_written(7));
    sanity.check("every byte of 64 is written", every_byte_is_written(64));
    sanity.check("every byte of 257 is written", every_byte_is_written(257));
    sanity.check("every byte of 4097 is written", every_byte_is_written(4097));
    sanity.check("nothing around the slice is written", nothing_else_is_written());
    sanity.check("two fills differ", two_fills_differ());
    sanity.check("u32 varies, in each byte", numbers_vary_32());
    sanity.check("u64 varies, in each byte", numbers_vary_64());
    let mut sample = vec![0u8; SAMPLE];
    sanity.check("1 MiB is filled", getrandom::fill(&mut sample) == Ok(()));
    sanity.check("as many ones as zeros, within six standard deviations", bits_are_balanced(&sample));
    sanity.check("each byte value as often as the others, within eight", values_are_balanced(&sample));
    println!(
        "sanity checks, which are no evidence of randomness: {} passed, {} failed",
        sanity.passed, sanity.failed
    );

    let passed = errors.passed + sanity.passed;
    let failed = errors.failed + sanity.failed;
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || errors.passed < 2 {
        std::process::exit(1);
    }
}
