// Copyright 2026 The getrandom-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `getrandom` 0.4.4.
//!
//! Only the error type has answers that can be written down: what the kernel gives is different each time. A
//! case is a line `KIND N NUMBER SAME`, with all numbers in base 10:
//!
//! - `k`: the constant number N, where 0 is `UNSUPPORTED`, 1 is `ERRNO_NOT_POSITIVE` and 2 is `UNEXPECTED`
//! - `c`: `Error::new_custom(N)`
//!
//! NUMBER is what `raw_os_error` gives, or 0 for `None`. SAME has a bit for each error that equals this one: 1 for
//! `UNSUPPORTED`, 2 for `ERRNO_NOT_POSITIVE`, 4 for `UNEXPECTED`, 8 for `new_custom(0)`, 16 for `new_custom(N)` and
//! 32 for `new_custom(N ^ 1)`.

use getrandom::Error;
use std::io::Write;

fn line(out: &mut impl Write, kind: char, n: u16, error: Error) {
    let number = error.raw_os_error().unwrap_or(0);
    let others = [
        Error::UNSUPPORTED,
        Error::ERRNO_NOT_POSITIVE,
        Error::UNEXPECTED,
        Error::new_custom(0),
        Error::new_custom(n),
        Error::new_custom(n ^ 1),
    ];
    let mut same = 0;
    for (bit, other) in others.iter().enumerate() {
        if error == *other {
            same |= 1 << bit;
        }
    }
    writeln!(out, "{} {} {} {}", kind, n, number, same).unwrap();
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let file = std::fs::File::create(path).expect("cannot create the file");
    let mut out = std::io::BufWriter::new(file);
    line(&mut out, 'k', 0, Error::UNSUPPORTED);
    line(&mut out, 'k', 1, Error::ERRNO_NOT_POSITIVE);
    line(&mut out, 'k', 2, Error::UNEXPECTED);
    for n in 0..=u16::MAX {
        line(&mut out, 'c', n, Error::new_custom(n));
    }
}
