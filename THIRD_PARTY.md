# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `getrandom`

Copyright (c) 2018-2026 The rust-random Project Developers and (c) 2014 The Rust Project Developers, under the
[MIT](licenses/getrandom/LICENSE-MIT) or [Apache-2.0](licenses/getrandom/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `getrandom/src/lib.rt` | The interface of version 0.4.4, in its `src/lib.rs` and `src/util.rs`: the names, the signatures and what each function does |
| `getrandom/src/error.rt` | Its `src/error.rs`: the constants and their codes, `new_custom`, `raw_os_error` and `from_neg_error_code` |
| `getrandom/src/linux_raw.rt` | The loop of `fill_inner` in its `src/backends/linux_raw.rs`, written again for Rattle's system call |
| `getrandom/specs/Lib.antt` | The same loop and codes, as a specification |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The same loop elsewhere in Rattle

The [README](README.md) names other projects that call the system call in a loop. Nothing here comes from them.

## The system call

What Linux answers is described from its manual page,
[getrandom(2)](https://man7.org/linux/man-pages/man2/getrandom.2.html), and from Rattle's model. The limit of
2,147,479,552 bytes for one call, which `tests/short_read` relies on, is Linux's `MAX_RW_COUNT`. No text is copied from
either.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them. The system call is made by its
`std::os::linux::getrandom`.
