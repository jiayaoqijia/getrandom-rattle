# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/getrandom-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.
- A system call that the contracts don't allow, or a byte of a filled buffer that no call wrote.

These are known, so they need no report:

- Nothing here says that the bytes are random or hard to guess. They are what the kernel gives. A weak or unseeded
  generator in the kernel, or in a virtual machine below it, is not a bug of this library.
- No call is proved to return. `getrandom` waits until the kernel's pool is seeded, and may be interrupted any
  number of times.
- The proofs say nothing about time, memory use or timing attacks, about copies of the bytes that are left in
  memory, and a program can end because it has no stack or heap left.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
