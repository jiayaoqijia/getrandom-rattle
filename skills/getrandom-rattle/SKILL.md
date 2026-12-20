---
name: getrandom-rattle
description: "Use getrandom-rattle, bytes from the Linux kernel's random number generator for Rattle, with proved contracts about the system calls. Use when Rattle code (.rt files) needs a key, a nonce, a seed or a random number from the system, when porting Rust code that uses the `getrandom` crate, or when a proof has to say which system calls a function made and where its bytes came from."
license: GPL-3.0-only
---

# getrandom-rattle

`fill`, `u32` and `u64` of the Rust crate `getrandom`, for Linux on x86-64. Their contracts are about the system calls:
which were made, and that the buffer is what the kernel answered. They are proved, so your own proofs can build on
them.

**Never say that this library proves randomness.** It proves where the bytes come from. That they are random or hard to
guess is the kernel's promise, and no contract here says it. Say so to the user when they ask what is proved.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `getrandom-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/getrandom-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "getrandom_rattle")
   local_path_override(module_name = "getrandom_rattle", path = "../getrandom-rattle")
   ```

3. Add `"@getrandom_rattle//getrandom"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a program with a contract and its proof, and [`example/coin`](../../example/coin) is one
whose `main` has a contract. Copy from them, since every build of the library checks them.

## Call it

```rattle
use getrandom::Error;

let mut key = [0u8; 32];
match getrandom::fill(&mut key) {
    Ok(()) => {}                                   // every byte of `key` is from the kernel
    Err(error) => match error.raw_os_error() {
        Some(number) => {}                         // the kernel's error number, such as 38 for ENOSYS
        None => {}                                 // Error::UNEXPECTED: no bytes, or too many
    },
}
let seed = getrandom::u64();                       // Result<u64, Error>
```

- **A caller needs a clause about IO, or `#[unconfined]`.** A function with neither can't call `fill`. A `main` that
  prints is `#[unconfined]`. A function that should promise something about its calls has `always io { .. }`, and to be
  called from such a `main` it is `#[unconfined]` too, as `new_key` is in the example.
- **The functions are `#[partial]`**: a call may wait, and nothing proves that it returns. A `#[total]` function can't
  call them.
- **There is no `fill_uninit`.** Fill an array of zeros.
- **There is no fallback to `/dev/urandom`.** If the kernel refuses the call, `fill` returns its error.
- **`Error` has no `Debug` or `Display`.** Compare it with `Error::UNEXPECTED`, or print `raw_os_error()`, and take a
  `Result<_, Error>` apart with `match`.
- **On an error, the buffer may be partly written.** Don't use it.
- **`u32` and `u64` are little-endian**, the machine's order, as the Rust crate gives on x86-64.

## Prove with it

`Rattle.getrandom.specs` has the words, over `List Exchange`, the list of a program's system calls:

| Word | Meaning |
|:--|:--|
| `step left answer` | What follows an answer when `left` bytes were asked for: `more next`, `filled` or `failed error` |
| `Asks left call` | The call is `getrandom` for `left` bytes with no flags |
| `written call` | The bytes that the call counts |
| `joined calls` | Those of all the calls, in order |
| `Asked size calls left` | Each call asked for all that was left, and none of them ended the loop |
| `Ends size calls end` | The same, and one last call whose answer gives `end` |
| `Asking size before now` | For `always io`: since `before`, only such calls were made |
| `Fills before after old new result` | The contract of `fill` |
| `Gives size before after result` | The contract of `u32` with 4, and of `u64` with 8 |
| `little_endian bytes` | The number, where the first byte counts least |

A function with `io` clauses sees these facts after a call:

| After | The fact is |
|:--|:--|
| `getrandom::fill(&mut key)` | `known.fill.ensures.io : Fills io_before known.fill.io old known.borrow-fill.new known.fill.result` |
| `getrandom::u32()` | `known.u32.ensures.io : Gives 4 io_before known.u32.io known.u32.result` |

`Fills` and `Gives` hold an `elim` on the result. After a `match` or a `?`, rewrite with the arm's equation, as in
`rw way.in-Ok.is at known.fill.ensures.io`, and take the parts apart with a `let (calls, logged, ..) = ..`. Tuples nest
exactly as the definition does. The default tactic often finds the whole goal, as it does for `new_key` in the example.

Your own `always io` has to follow from the callee's. If your function makes one call of `fill` on a buffer of `n`
bytes and nothing else, write `always io { Own (Asking n io.old) io.log }`, and the goal is the callee's own claim.

`Rattle.getrandom.specs.Lemmas` has laws for callers:

| Lemma | Says |
|:--|:--|
| `filled_is_all left answer is` | `(answer ≡ pos left) × (0 < left)`, from `step left answer ≡ filled` |
| `more_is_short left next answer is` | The answer was -4, or a count above 0 and below `left` |
| `interrupted_goes_on left` | `step left (negsuc 3) ≡ more left` |
| `error_is_returned left k other small` | The step fails with `error_of (negsuc k)`, whose `raw_os_error` is `Some (pos (suc k))` |
| `joined_snoc calls call` | `joined (calls ++ [ call ]) ≡ joined calls ++ written call` |
| `asked_within size calls left asked` | `left ≤ size` |
| `asked_start size calls left asked empty` | `left ≡ size`, if no call was made |

For a claim about a whole program, `main` needs the contract. [`example/coin`](../../example/coin) shows it:
`always io { specs.Own (specs.Asking 1 []) io.log }`, an `ensures io` over `specs.all_calls io.log`, and a proof that
starts with `rw (only_own ends)`, from `Rattle.std.specs.Lemmas.Claims`. Such a `main` can't print.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does. A function that is `#[unconfined]` and has `io` clauses is proved twice, once without the log,
  and only the build checks that second proof. A loop in such a function needs an invariant for each: see
  `linux_raw-fill_inner` and `linux_raw-fill_inner-io` in [`getrandom/proofs/Invariants.antt`](../../getrandom/proofs/Invariants.antt).
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Tests of random bytes are sanity checks. Don't present a test that passes as evidence of randomness.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
