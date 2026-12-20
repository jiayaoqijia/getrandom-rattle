<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">getrandom-rattle</h1>

<p align="center">
  <strong>Bytes from the kernel, with the system calls proved</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-random/getrandom"><code>getrandom</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#what-nobody-proves"><img src="https://img.shields.io/badge/randomness-the%20kernel%27s%2C%20not%20proved-yellow" alt="randomness: the kernel's, not proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20getrandom%200.4.4-65%2C539%20cases-blue" alt="tested against getrandom 0.4.4: 65,539 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-random/getrandom"><img src="https://img.shields.io/badge/port%20of-getrandom-dea584?logo=rust&amp;logoColor=white" alt="port of: getrandom" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#what-nobody-proves">Limits</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **This library makes two promises, and only the first can be proved.**
>
> 1. *Where the bytes come from.* A call that returns `Ok` has made the system call `getrandom` until the buffer was
>    full, and the buffer is, byte for byte, what those calls answered. A short read is continued and never counted
>    as done. An interrupted call is made again. Any other error is returned with its number. No other system call is
>    made, and nothing is read or written out of bounds. `u32` and `u64` are those bytes in little-endian order. This
>    is **proved**, for every buffer and every sequence of answers that Rattle's model of Linux allows.
> 2. *That the bytes are random.* No contract can say that. A contract speaks of what the program does, and the
>    program only passes on what the kernel gives. If the kernel answered with zeros, every proof here would still
>    hold. The randomness is **the kernel's promise, not this library's**, and it is not proved, here or anywhere in
>    Rattle. The [tests](#tests) look at the bytes, but only as a sanity check: they would pass for a counter.
>
> Nothing is proved about whether a call returns, either. [What nobody proves](#what-nobody-proves) has the list.

A key, a nonce or a seed has to come from the operating system. The Rust crate `getrandom` asks for one in the same way
on every system. This is that crate in Rattle, for Linux on x86-64: the functions `fill`, `u32` and `u64`, and the error
type. Each has a contract about the system calls that it makes, so a program that uses them can prove which calls it
made and where each byte of its key came from.

```rust
use getrandom::Error;

let mut buffer = [0u8; 5];
assert!(getrandom::fill(&mut buffer) == Ok(()));
println!("5 bytes: {:?}", buffer);

match getrandom::u32() {
    Ok(number) => println!("u32: {}", number),
    Err(error) => report(error),
}

// An empty buffer is filled without a system call.
assert!(getrandom::fill(&mut []) == Ok(()));

// The crate's own errors have no number of the kernel, and a caller can make its own.
assert!(Error::UNEXPECTED.raw_os_error() == None);
assert!(Error::new_custom(7) != Error::new_custom(8));
```

| Claim | Basis |
|:--|:--|
| After `Ok`, the buffer is what the calls of `getrandom` answered, joined. Each call asked for all that was left, with no flags | **Proved**, under Rattle's model of the system call |
| A short read is continued, `EINTR` is tried again, no bytes or too many give `UNEXPECTED`, and any other error is returned with its number | **Proved** |
| `fill`, `u32` and `u64` make no other system call | **Proved** |
| `u32` and `u64` are four and eight such bytes, the first byte counting least | **Proved** |
| `raw_os_error` and `new_custom` give exactly what the specification says | **Proved** |
| Nothing reads or writes memory that it shouldn't, or panics. There is no `unsafe` code | **Proved** |
| The error type behaves as that of the Rust crate, in 65,539 cases | **Tested** |
| A real short read is continued: a buffer of 2 GiB takes two calls | **Tested**, and seen once with `strace` |
| An interrupted call and an error of the kernel are handled as proved | **Proved only**: no test here can make the kernel give them |
| A call takes as long as the Rust crate's, within 1%, since nearly all of the time is the kernel's | **Measured**, on one machine |
| A call returns | **No claim**. The kernel may wait for its pool to be seeded, and may interrupt a call any number of times |
| The bytes are random, or hard to guess | **No claim**. That is the kernel's promise |

**Related work.** No other port of `getrandom` to Rattle was found on GitHub on 2026-12-21, by searches for the name in
repositories and in `.rt` files. Several projects have the same loop inside a larger function, without a contract:

- Rattle's own library has the system call as
  [`std::os::linux::getrandom`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/std/src/os/linux.rt),
  with the contract that this port builds on. Its two private callers, for the keys of a `HashMap` and for the id of a
  DNS question, ask again until one call gives all bytes, and have no contract.
- [johnpyp/rattle-libs](https://github.com/johnpyp/rattle-libs/blob/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/cryptography/core/secret.rt)
  fills a secret, a UUID and a WebSocket mask with a loop that continues short reads and retries an interruption, as
  here.
- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36)
  calls the system call in its `tls13`. Its `fastrand` is a generator with a seed, which is another thing.

This port adds the interface of the Rust crate, and a contract that says of every byte where it came from.

## Features

- **A contract over the system calls**: which calls were made, in which order, with which arguments, and what the
  buffer holds afterwards.
- **Every answer of the kernel is covered**: a full read, a short read, no bytes, too many, an interruption, and each
  error number.
- **Two promises kept apart**: what is proved is the plumbing. The randomness is the kernel's, and every page here says
  so.
- **A whole program with a theorem**: [`example/coin`](example/coin) flips a coin, and its `main` is proved to make
  no system call but `getrandom` for one byte.
- **No `unsafe` code**, and no dependency but Rattle's standard library.
- **The functions of the Rust crate**, without [`fill_uninit` and the other backends](#what-is-missing).

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/getrandom-rattle.git
cd getrandom-rattle
bazel build //...
bazel run //example

# Write the cases for the error type with the Rust crate, and replay them with the proved program.
# The same program then runs the sanity checks.
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/getrandom.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/getrandom.txt

# A real short read. This needs 2 GiB of memory and some seconds.
bazel run //tests/short_read
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more. `bazel run //example/coin` flips the coin: its exit status is 0 or 1.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "getrandom_rattle")
local_path_override(module_name = "getrandom_rattle", path = "../getrandom-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@getrandom_rattle//getrandom",
    ],
)
```

## What nobody proves

- **That the bytes are random.** The specification never uses the word. To the proof, a call's answer is a list of
  numbers below 256 that the kernel chose. Whether an attacker can guess them depends on the kernel's generator, on
  how it was seeded, and on the machine below it. Read the kernel's
  [documentation](https://man7.org/linux/man-pages/man2/getrandom.2.html) for that, not this page.
- **That a call returns.** The functions are `#[partial]`. With no flags, `getrandom` waits until the kernel's pool
  has been seeded once, which can take long early in a boot. The model also lets the kernel interrupt a call again
  and again, and the loop then asks again and again, as the Rust crate's does. So the build
  [accepts a planted bug](#tests) that never returns, and only a test finds it.
- **That the model of Linux is right.** The proof is about Rattle's model of the system call, which
  [the next section](#the-model-of-the-system-call) describes. It is a few lines, and it is Rattle's, not this
  library's.
- **That the bytes stay secret.** Nothing is said about copies in registers, on the stack or in swap, or about timing.
  The buffer is the caller's.

On an error, nothing is promised of what the buffer holds, as in the Rust crate.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts speak of the
list of system calls that a function has made. These are the definitions that they rest on, from
[`getrandom/specs/Lib.antt`](getrandom/specs/Lib.antt). An answer is a count of bytes, or minus an error number:
`pos n` is `n`, and `negsuc k` is `-(k + 1)`, so `negsuc 3` is -4, which is `EINTR`.

```
-- What follows an answer, when `left` bytes were asked for.
step left (pos zero) = failed UNEXPECTED
step left (pos (suc n)) =
    cond (ltb left (suc n)) (failed UNEXPECTED) (cond (eqb (suc n) left) filled (more (left - suc n)))
step left (negsuc k) = cond (eqb k 3) (more left) (failed (error_of (negsuc k)))

-- The call asks for `left` bytes, with no flags.
Asks left call = call.request ≡ request "getrandom" [ left, 0 ] []

-- The bytes that a call counts: the first `count` of those that the kernel wrote.
written call = elim call.result [ pos count ↦ take count (get_or call.received 0 []) | negsuc _ ↦ [] ]

joined [] = []
joined (call ∷ rest) = written call ++ joined rest

-- Each call asked for all that was then left, and each answer was a short read or an interruption.
data Asked (size : ℕ) : (calls : List Exchange) (left : ℕ) → Type 0 where
  none_yet : Asked size [] size
  one_more : (calls : List Exchange) (left : ℕ) (call : Exchange) (next : ℕ)
      → Asked size calls left → Asks left call → step left call.result ≡ more next
      → Asked size (calls ++ [ call ]) next

-- The same, and then one last call, whose answer is `end`.
Ends size calls end =
    (earlier : List Exchange) × (left : ℕ) × (last : Exchange) × Asked size earlier left
    × (earlier ++ [ last ] ≡ calls) × Asks left last × (step left last.result ≡ end)
```

And this is the contract of `fill`. `before` and `after` are the caller's system calls when `fill` starts and when it
returns, and `old` and `new` are the buffer:

```
Fills before after old new result =
    (calls : List Exchange) × (before ++ calls ≡ after)
    × elim result [
      | Ok _ ↦
          (length old ≡ 0 → calls ≡ []) × (0 < length old → Ends (length old) calls filled)
          × (new ≡ joined calls)
      | Err error ↦ (0 < length old) × Ends (length old) calls (failed error)
    ]
```

So `Ok` comes only after a call that answered exactly what was left, and then every byte of the buffer is one that a
call counted. `Err` comes only from a last call that failed, with that call's error. A second clause, `always io`, says
that the same holds after each single call, so a program that is killed half way has made no other call either.

```mermaid
flowchart LR
    src["<b>getrandom/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>getrandom/specs</b><br/>what the calls must be"] --> rattle
    model["<b>Rattle's model</b><br/>what Linux may answer"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>getrandom/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `fill` | `Fills`, as above: the calls, their order and arguments, the result, and the buffer after `Ok` |
| `u32`, `u64` | The same calls for 4 or 8 bytes. After `Ok` the calls counted exactly that many bytes, and the number is `little_endian` of them |
| `Error::raw_os_error` | The kernel's error number for a negative code, and `None` for the crate's own errors, a caller's, and -2,147,483,648 |
| `Error::new_custom` | The code 131,072 + `n` |
| `Error::UNSUPPORTED`, `ERRNO_NOT_POSITIVE`, `UNEXPECTED` | The codes 65,536, 65,537 and 65,538, as in the Rust crate |

Nothing panics. The functions of `Error` always end. [`getrandom/specs/Lemmas.antt`](getrandom/specs/Lemmas.antt) has
laws for callers:

| Lemma | Says |
|:--|:--|
| `filled_is_all` | `Ok` comes only from an answer of exactly what was left, which is more than nothing |
| `more_is_short` | Another call comes only after an interruption, or after a short read that wasn't empty |
| `interrupted_goes_on` | An interruption is never returned as an error |
| `error_is_returned` | Any other error of the kernel is returned, and `raw_os_error` gives its number |
| `joined_snoc`, `written_nothing` | The bytes of the calls so far and one more, and that a failed call adds none |
| `asked_within`, `asked_start` | The bytes still to come never grow, and all are to come before the first call |

[`getrandom/proofs/Examples.antt`](getrandom/proofs/Examples.antt) has runs that the proof checker computes, such as a
buffer of 8 bytes that takes a short read, an interruption and a last call. It also shows two things that the contract
refuses: a short read alone is no `Ok`, and an interruption alone is no `Err`.

[`example`](example) has a function that makes a key and proves that the key is what the kernel answered.
[`example/coin`](example/coin) goes further, since its `main` has a contract. So Rattle's theorem for that program
says that all its system calls are those of one `fill` of one byte, and that its exit status is that byte's lowest
bit, or 2 after an error.

### The model of the system call

The proof needs to know what Linux may answer. Rattle says that in its
[table of system calls](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/linux/signatures/src/Shapes.antt)
and in the contract of `std::os::linux::getrandom`. For this call it says:

- The answer is a count, or a negative number above -4,096.
- The kernel wrote some bytes at the start of the buffer, and left the rest of the buffer as it was. A count is never
  more than the bytes that it wrote. It may have written more than it counts, and the proof takes only what is counted,
  as the next call overwrites the rest.
- The call is recorded in the program's list of system calls, with its name, the buffer's length and the flags.

The model doesn't say that the count is above 0, that the call returns, or anything about the bytes. So the code
checks for a count of 0. Its check for a count above the buffer's length can't fail under the model, and is kept from
the Rust crate.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the definitions above, and the contracts in
  [`getrandom/src/lib.rt`](getrandom/src/lib.rt) and [`getrandom/src/error.rt`](getrandom/src/error.rt).
- **Rattle's model of Linux**, as above. If the kernel does something that the model doesn't allow, the proof says
  nothing about that run.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. A claim about all of a program's system calls needs a `main` with a contract, as
  [`example/coin`](example/coin) has. A `main` that prints, as that of [`example`](example), is `#[unconfined]` and
  promises nothing about its calls.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 103 | 95 | 437 |

The code is short, and most of the proof is about one loop: what one more call does to the list of calls and to the
buffer, for each of the six things that the kernel may answer. `fill`, `u32`, `u64` and the functions of `Error` need
no proof of their own, since the default tactic finds them from the contract of the loop.

## Design

The backend is the Rust crate's `linux_raw`: the system call itself, with no C library in between.

```mermaid
flowchart LR
    ask["<b>getrandom</b><br/>the rest of the buffer, no flags"] --> what{"the answer"}
    what -- "all that was left" --> ok["Ok"]
    what -- "fewer bytes" --> cut["<b>skip</b> what was written"]
    cut --> ask
    what -- "-4, EINTR" --> ask
    what -- "0 bytes, or too many" --> odd["Err(UNEXPECTED)"]
    what -- "another negative number" --> err["Err with that number"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class ask,cut step
    class ok done
    class odd,err bad
```

`fill` skips the loop for an empty buffer. `u32` and `u64` fill an array of 4 or 8 bytes and read it as a number. The
Rust crate writes the bytes straight into the number's memory, which gives the machine's byte order. On x86-64 that is
little-endian, and the contract here says so.

The functions have clauses about IO and are also `#[unconfined]`, as `std::io::read` is in Rattle's library. So a
function with a contract about its system calls can call them and use what they promise, and so can a `main` that
prints.

## API

| Part | Available |
|:--|:--|
| Functions | `fill`, `u32`, `u64` |
| `Error` | `UNSUPPORTED`, `ERRNO_NOT_POSITIVE`, `UNEXPECTED`, `new_custom`, `raw_os_error`, with `Clone`, `Copy`, `PartialEq`, `Eq` |

The code of an error is negative for an error of the kernel, so `raw_os_error` gives `Some(4)` for -4. The crate's own
errors start at 65,536, and a caller's at 131,072.

### What is missing

- `fill_uninit`. Rattle's system call takes a slice of bytes that are initialized, and a slice of `MaybeUninit<u8>`
  would need raw pointers and a proof by hand. Fill an array of zeros with `fill`.
- The fallback to `/dev/urandom`. The Rust crate's default backend for glibc looks up the C library's `getrandom`, and
  reads the file if the kernel has no such call or a filter refuses it. The backend that is ported here, `linux_raw`,
  has no fallback in the Rust crate either. On a kernel before 3.17, `fill` returns the error 38, `ENOSYS`.
- Every other system and backend, custom backends, and `SysRng` for `rand_core`.
- `Debug`, `Display` and `core::error::Error` for `Error`, and its conversion to `std::io::Error`. Use `raw_os_error`
  and compare with the constants, as [`example`](example) does.
- The name `getrandom::getrandom`, which the Rust crate dropped in version 0.3.

Some details differ from the Rust crate. `Error` holds a plain `i32` and not a `NonZeroI32`, so an `Option<Error>` is
larger here. The Rust code turns the answer into a `usize` and an `i32` with `try_from`, where this port compares, with
the same results.

The [RustSec advisory database](https://github.com/rustsec/advisory-db) had no folder for `getrandom`, and so no
advisory, on 2026-12-21.

## Use it with an AI model

[`skills/getrandom-rattle`](skills/getrandom-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises and what it doesn't, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/getrandom-rattle
/plugin install getrandom-rattle@getrandom-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/getrandom-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Make a 32-byte session key, and prove that the function asks the system for nothing but those bytes.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`getrandom/src`](getrandom/src) | The code, with its contracts |
| [`getrandom/specs`](getrandom/specs) | What the calls must be, and laws for callers |
| [`getrandom/proofs`](getrandom/proofs) | The proofs, and known runs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`example/coin`](example/coin) | A whole program whose `main` has a contract about all its system calls |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes cases for the error type with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them, and runs the sanity checks |
| [`tests/short_read`](tests/short_read) | A buffer that one call can't fill |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

There are three kinds, and they show different things.

**The error type, against the Rust crate.** The proved program replays 65,539 cases that the Rust crate 0.4.4 wrote:
the three constants and every `new_custom(n)`, each with what `raw_os_error` gives and with which other errors it
equals. Only this part can be compared with the crate, because what the kernel gives is different each time.

**Sanity checks, which are no evidence of randomness.** The same program calls the kernel and checks 14 things. An
empty buffer and every size up to 512 give `Ok`. In 64 fills, each byte of a buffer of 1, 7, 64, 257 and 4,097 bytes
differs at least once from the pattern that it had, so no byte is left out. The bytes around a slice stay as they
were. Two fills of 32 bytes differ. Sixteen numbers from `u32` and from `u64` aren't all equal, and each of their bytes
is not 0 at least once. In 1 MiB, the ones number half of the bits within six standard deviations, and each value of a
byte comes as often as the others within eight. A counter passes all of these. They would catch a buffer that stays as
it was, and nothing subtler.

**A real short read.** Linux gives at most 2,147,479,552 bytes in one call. `tests/short_read` fills a buffer of 2 GiB,
which is 4,096 bytes more, and checks that those last bytes were written too. `strace` showed the two calls on one
run:

```
getrandom("\x25\xc0\x0b\x73"..., 2147483648, 0) = 2147479552
getrandom("\xa3\x2f\x48\xe3"..., 4096, 0) = 4096
```

No test here can make the kernel interrupt a call or refuse one. Those paths are proved, and the proof checker
computes [examples](getrandom/proofs/Examples.antt) of them from the specification, but no test runs them.

<details>
<summary><b>21 planted bugs, and the build refused each one</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a short read counted as done, so that the rest of the buffer is never asked for
- `EINTR` returned as an error, by comparing with -11
- the flag `GRND_RANDOM` in each call
- an answer of no bytes taken as `Ok`
- an answer of one byte more than was asked for allowed
- an error of the kernel swallowed, with `Ok` returned
- every error of the kernel reported as `EINTR`
- the lowest error code of `from_answer` lost
- `fill` swallowing the error of the loop
- `fill` asking for half of the buffer
- `fill` filling the buffer twice
- `u32` in big-endian order, and `u32` asking for two bytes only
- `u64` in big-endian order, `u64` returning 0 after an error, and `u64` making another system call, `getpid`
- `raw_os_error` giving the negative code itself, and taking 0 for an error of the kernel
- `new_custom` starting at 65,536, where the crate's own errors are
- `from_neg_error_code` keeping 0 as a code
- `UNEXPECTED` with the code of `ERRNO_NOT_POSITIVE`

A function that prints, or that makes a call which its contract doesn't name, is refused in the same way.

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it. One that the build refused only because a step had another
name was planted again with the same steps and another value.

**One planted bug that the build accepts.** No contract says that a call returns. So this one builds:

- `fill` never returns for a buffer of 33 bytes

The sanity check "every size from 0 to 512" finds it, by not ending: under `timeout 20`, the test was killed. That is
the part of this library which is tested and not proved.

</details>

## Benchmarks

Nanoseconds for one call, and the lower the better. `Rust` is `getrandom` 0.4.4, compiled by rustc 1.97.1 with LTO. Its
default backend on this system calls the C library's `getrandom`. The last column is the backend that this port
follows, `linux_raw`, with rustc told to assume AVX2 as Rattle always does.

| Call | Rattle | Rust, default backend | Rust, `linux_raw` and AVX2 |
|:--|--:|--:|--:|
| `fill`, 16 bytes | 1,187 | 1,191 | 1,185 |
| `fill`, 32 bytes | 1,192 | 1,192 | 1,184 |
| `fill`, 256 bytes | 2,156 | 2,159 | 2,151 |
| `fill`, 4 KiB | 16,292 | 16,319 | 16,293 |
| `fill`, 64 KiB | 242,556 | 242,929 | 242,336 |
| `fill`, 1 MiB | 3,866,876 | 3,865,491 | 3,869,183 |
| `u32` | 1,188 | 1,185 | 1,187 |
| `u64` | 1,191 | 1,183 | 1,187 |

The three are equal within 1%, which is less than one run differs from the next. Each call enters the kernel, and
that is nearly all of the time: about 1.2 microseconds for a small buffer, and 270 MB/s for a large one. So this says
little about the code on either side.

Where the C library answers small requests from the vDSO without entering the kernel, as glibc can from version 2.41
on a recent kernel, the Rust crate's default backend will be much faster for small buffers than this port, which
always makes the system call. That wasn't measured: the machine's glibc is 2.39.

Each number is the best of three runs of the best of nine timings, on a virtual machine with an Intel Xeon at 2.2 GHz
and Linux 7.0, on 2026-12-21. Run them with `bazel run //bench` and, in `bench/rust`, `cargo run --release`.

## FAQ

### Are the bytes random?

They are what Linux gives for `getrandom` with no flags: the output of the kernel's generator, once it has been
seeded. This library adds nothing to them and takes nothing away, and that much is proved. How good they are isn't,
and can't be, by a proof about this code.

### Can I use it for keys?

The Rust crate is used for that, and this port asks the kernel in the same way. But this is a research project that
nobody has audited, so don't use it where a key matters.

### What does the proof give me that a test doesn't?

A test can't make the kernel give a short read of 3 bytes, an interruption, and then an error. The proof covers every
such sequence. A bug that returns `Ok` after a short read, and leaves part of a key as zeros, is a real kind of bug,
and the build refuses it.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `getrandom` there.

### Why can't my function call `fill`?

A function with no clause about IO does none, in Rattle. Give it `always io { .. }` and say what it may do, as
[`example`](example) does, or mark it `#[unconfined]` if you need no claim about its system calls.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //getrandom:getrandom.dev` is faster than a build and lists the
goals that are open, but it gives no verdict, and it doesn't check the functions as an `#[unconfined]` caller sees
them.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/getrandom-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does. A weak
generator in the kernel doesn't.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

getrandom-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface and the loop follow [`getrandom`](https://github.com/rust-random/getrandom), copyright (c) 2018-2026 The
rust-random Project Developers and (c) 2014 The Rust Project Developers, which is under the MIT or Apache-2.0 license,
as you choose. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
