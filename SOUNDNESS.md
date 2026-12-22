# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

> [!IMPORTANT]
> **Only tested, not proved:** that decoding the text of any bytes gives them back. The step for one group of five
> bytes is proved (`unquint-quint`), and so are the texts of RFC 4648, but not the law for every input. The tests
> check it in 96,561 cases against the Rust crate. Error messages (`Display`) are tested too, and have no contract.

## What is proved

**Encoding gives exactly the text of the bytes**, for every slice of bytes and every encoding: any alphabet of 32
ASCII characters, with or without padding, and taking the bytes from the front or from the end. The contracts are in
[`base32/src/lib.rt`](base32/src/lib.rt), and the text is defined in [`base32/specs/Lib.antt`](base32/specs/Lib.antt).
`encode_buf` gives `BufferTooSmall` with the length that it needs if the slice is too short, and leaves it as it was.

**Decoding gives exactly the bytes, or exactly the error**, for every text. The definition says which texts are
refused, and in which order the crate checks them: a length that no text of the encoding has (`InvalidLength`), a
wrong number of padding characters (`InvalidPadding`), too little room (`BufferTooSmall`), the first character with no
symbol and its place (`InvalidSymbol`), and bits past the last byte that aren't 0 (`Noncanonical`). Every other text is
taken. `decode_buf` leaves the slice as `after` says, also after an error.

**Making an encoding gives exactly its table.** `new`, `with_symbol`, `with_ignore_case`, `with_padding` and
`with_reversed` are proved against `table`, `set` and `cased`. The encodings that the crate provides are computed by
these functions while compiling.

**Laws for callers**, in [`base32/specs/Lemmas.antt`](base32/specs/Lemmas.antt): the bytes of a group come back from
its symbols, and without padding exactly the lengths that leave 1, 3 or 6 over a multiple of 8 are refused, while the
others stand for five bytes for each eight characters. [`base32/proofs/Examples.antt`](base32/proofs/Examples.antt) has
the examples of RFC 4648 and refused texts, computed from the definition.

**They never panic, and always end.** Where the crate panics, a contract requires instead: an alphabet or a symbol
that isn't ASCII, a padding that isn't ASCII when `encode` writes it, and a length near `usize::MAX` for
`encoded_length`.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- One function has an `unsafe` block, which turns the bytes of `encode` into a `String`. The build asks for a proof that
  they are valid UTF-8, and has it. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or
  adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does decoding undo encoding for every input? | The step for one group is proved, and the RFC's examples. The whole law is tested in the 96,561 cases |
| Is an error's message right? | The tests compare it with that of the Rust crate. It has no contract |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 96,561 cases give the same results. The contracts say nothing of the crate |
| Does the time depend on the data? | Yes: it reads tables indexed by the data. Don't use it where that matters |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the text.** It is 157 lines. [`base32/proofs/Examples.antt`](base32/proofs/Examples.antt)
  has known texts that the proof checker computes from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
