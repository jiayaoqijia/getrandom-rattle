# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

This library makes two promises. The first is about the system calls, and it is proved. The second is that the bytes
are random, and it is the kernel's. Nothing here proves it, and nothing could.

## What is proved

**`fill` makes only calls of `getrandom`, each for all that is left of the buffer, with no flags.** An empty buffer
makes none. The contracts are in [`getrandom/src/lib.rt`](getrandom/src/lib.rt), and their words are defined in
[`getrandom/specs/Lib.antt`](getrandom/specs/Lib.antt).

**`Ok` comes only after a call that answered exactly what was left.** A short read is followed by a call for the rest,
and an answer of -4, `EINTR`, by the same call again.

**After `Ok`, the buffer is what the calls counted, joined in order.** So no byte of it is left as it was before, and
none comes from anywhere but a call's answer.

**`Err` comes only from a last call that failed, with that call's error.** An answer of no bytes, or of more than were
asked for, gives `UNEXPECTED`. A negative answer other than -4 gives an error whose `raw_os_error` is that number.

**The same holds after each single call**, by the clause `always io`. So a program that stops half way has made no
other call either.

**`u32` and `u64` make those calls for 4 and 8 bytes**, and their result is the bytes that the calls counted, as a
number in little-endian order.

**`raw_os_error` and `new_custom` give exactly what the specification says**, and they end.

**Nothing panics.**

**Every program that Bazel builds here has no undefined behaviour.** Those are the ones in `example`, `example/coin`,
`tests/vector_test`, `tests/short_read` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised
memory.

**`example/coin` as a whole makes no system call but those of one `fill` of one byte**, and its exit status is the
lowest bit of that byte, or 2 after an error. Its `main` has a contract, so this is part of Rattle's theorem for the
executable. The other programs print, so their `main` is `#[unconfined]` and promises nothing about their calls.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds
  an axiom. The system call itself is made by `std::os::linux::getrandom` in Rattle's library, which has the one
  `unsafe` block on the way and its own proof.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the bytes random, or hard to guess? | Nothing here. They are what Linux gives for `getrandom` with no flags. If the kernel gave zeros, every proof would still hold. The [sanity checks](README.md#tests) would notice zeros, and little else |
| Does a call return? | Nothing. The functions are `#[partial]`. The kernel may wait until its pool is seeded, and the model lets it interrupt a call any number of times. A planted bug that never returns builds, and a test finds it |
| Is Rattle's model of the system call right? | It is short, and [the README](README.md#the-model-of-the-system-call) repeats it. A test fills a buffer of 2 GiB, where the kernel gives a short read, and `strace` showed the calls once |
| Are an interruption and an error of the kernel handled as the Rust crate handles them? | The specification follows the crate's code, and was compared with it by reading. No test can make the kernel give them |
| What does the buffer hold after an error? | Nothing is promised, as in the Rust crate |
| Does it behave as the Rust crate does? | The error type gives the same in 65,539 cases. For the rest, the contracts say nothing of the crate |
| Do the bytes stay secret? | Nothing. Copies may stay in registers, on the stack and in swap, and nothing is said about timing |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The specification.** It is about 80 lines. [`getrandom/proofs/Examples.antt`](getrandom/proofs/Examples.antt) has
  known runs that the proof checker computes from it, and two runs that it refuses.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **Rattle's model of Linux.** A call's answer is a count or a negative number above -4,096. The kernel wrote some
  bytes at the start of the buffer and left the rest alone, and it counts no more than it wrote. Each call is recorded
  with its name and arguments. If the kernel does anything else, the proof says nothing about that run.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor, as Rattle describes it.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.
- `bazel run //getrandom:getrandom.dev` doesn't check the functions as an `#[unconfined]` caller sees them. Only the
  build does.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
