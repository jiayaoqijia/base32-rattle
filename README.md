<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">base32-rattle</h1>

<p align="center">
  <strong>Base 32 in every common alphabet, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/andreasots/base32"><code>base32</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-1%20call%2C%20proved-brightgreen" alt="unsafe: 1 call, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20base32%201.0.0-96%2C561%20cases-blue" alt="tested against base32 1.0.0: 96,561 cases" /></a>
  <img src="https://img.shields.io/badge/round%20trip-tested%2C%20not%20proved-orange" alt="round trip: tested, not proved" />
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/andreasots/base32"><img src="https://img.shields.io/badge/port%20of-base32-dea584?logo=rust&amp;logoColor=white" alt="port of: base32" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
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
> **Only tested, not proved:** that decoding the text of any bytes gives them back. Each function is proved against
> the definition, and the step for one group of five bytes is proved, but the law for every input is checked by the
> tests only. Error messages are tested, and have no contract.

Base 32 writes bytes with 32 characters, five bits each, and so it survives where case or symbols don't: TOTP
secrets, onion addresses, Nix store paths, and file names. The Rust crate `base32` has the encodings of RFC 4648,
Crockford's, z-base-32 and Nix's, and lets you make others. This port has the same interface. It is proved that each
function gives exactly the text, the bytes or the error that a short definition says, for every input and every
encoding, and that the encodings are made as their definition says.

```rust
use base32::Error;

assert!(base32::RFC4648.encode(b"foobar") == "MZXW6YTBOI======");
assert!(base32::RFC4648_NOPAD.encode(b"foobar") == "MZXW6YTBOI");
assert!(base32::RFC4648.decode("MZXW6YTBOI======") == Ok(b"foobar".to_vec()));
assert!(base32::CROCKFORD.decode("csqpyrkie8") == Ok(b"foobar".to_vec()));

assert!(base32::RFC4648.decode("MZXW6YTBOI=====") == Err(Error::InvalidLength));
assert!(base32::RFC4648.decode("MZXW6YTBO=======") == Err(Error::InvalidPadding));
assert!(base32::RFC4648.decode("MZXW6YTBOJ======") == Err(Error::Noncanonical { extra: 64 }));
```

| Claim | Basis |
|:--|:--|
| Each function gives exactly the text, the bytes or the error of the definition, leaves a slice as the contract says, and reads or writes no memory that it shouldn't | **Proved**, for every input and every encoding |
| `new`, `with_symbol`, `with_ignore_case`, `with_padding` and `with_reversed` make exactly the table of the definition | **Proved** |
| The five bytes of a group come back from its eight symbols, and without padding exactly the lengths that leave 1, 3 or 6 over a multiple of 8 are refused | **Proved** |
| The examples of RFC 4648 | **Proved**, computed from the definition |
| Decoding the text of any bytes gives them back | **Tested** only |
| It gives the same results as the Rust crate, also the messages of the errors, in 96,561 cases | **Tested** |
| Decoding is about 1.3 times faster than the Rust crate from 40 bytes on, and encoding 1.04 to 1.2 times slower | **Measured**, on one machine |

## Features

- **Proved from the definition**, for texts and slices of every length, and for any alphabet of ASCII characters.
- **All the crate's encodings**: RFC 4648 with and without padding, in upper and lower case, its extended hex
  alphabet, Crockford's (either case, with I, L and O read as 1, 1 and 0), z-base-32, and Nix's, which takes the bytes
  from the end.
- **Your own**: `Encoding::new` with any 32 characters, and `with_symbol`, `with_ignore_case`, `with_padding` and
  `with_reversed`. They are `const`, so an encoding is made while compiling.
- **Exact errors**: the place and the character with no symbol, the bits that are set past the last byte, a wrong length
  or padding, and the room that a slice needs.
- **What a slice holds after an error is proved too.** As in the crate, `decode_buf` has then written the groups before
  the bad one.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be
done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/base32-rattle.git
cd base32-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/base32.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/base32.txt

# Compare the speed with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about 25 minutes here. This library's
own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "base32_rattle")
local_path_override(module_name = "base32_rattle", path = "../base32-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@base32_rattle//base32",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the core of the
definition that the contracts rest on, from [`base32/specs/Lib.antt`](base32/specs/Lib.antt). Texts and slices are
lists of bytes:

```
quint a b c d e = [ a / 8, a % 8 * 4 + b / 64, b / 2 % 32, b % 2 * 16 + c / 16,
                    c % 16 * 2 + d / 128, d / 4 % 32, d % 4 * 8 + e / 32, e % 32 ]

group alphabet s j = map (sym alphabet) (quint (at s (5 * j)) … (at s (5 * j + 4)))    -- 0 past the end

encode alphabet padding reversed bytes =
    take (symbols n) of the groups of (oriented reversed bytes), then the padding to fill the last group of eight

decoded_length padding text = Ok of the number of bytes, or Err InvalidLength, or Err InvalidPadding

decode alphabet inv padding reversed room text =
    the length, then the room (BufferTooSmall), then each group of eight characters, read through inv:
    the first with no symbol gives InvalidSymbol with its place; then the bits past the last byte (Noncanonical)
```

The full text, in AnTT, is 157 lines. A character in place of the padding at the end of the last
group, and every place past the end of the text, is read as the first character of the alphabet, as in the crate.

```mermaid
flowchart LR
    src["<b>base32/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>base32/specs</b><br/>what a text stands for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>base32/proofs</b><br/>answers to the goals"] --> antt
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
| `Encoding::new` | The alphabet, `table alphabet 32` (a later place wins, as in the crate), no padding, not reversed |
| `with_symbol`, `with_ignore_case` | The table with one entry set, or with `cased`: each letter that is read gives its symbol to the other case |
| `with_padding`, `with_reversed` | The same encoding with the padding or the order changed |
| `encoded_length` | `encoded_length`: eight characters for each group of five bytes, less the padding if there is none |
| `encode` | `encode` of the bytes |
| `encode_buf` | If the slice has room, its start holds the text, the result is that part, and the rest is as it was. Otherwise `BufferTooSmall` with the length, and the slice is as it was |
| `decoded_length` | `decoded_length` of the text |
| `decode` | `decode_vec`: `decode` with room for exactly the bytes |
| `decode_buf` | `decode` with the room of the slice. The slice then holds the bytes, or `after` the error |

Nothing panics, and every call ends. [`base32/specs/Lemmas.antt`](base32/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `unquint-quint` | The five bytes of a group come back from its eight symbols |
| `unpadded-refused` | Without padding, a text whose length leaves 1, 3 or 6 over a multiple of 8 is refused with `InvalidLength` |
| `unpadded-size` | Any other length stands for five bytes for each eight characters, rounded down |
| `ascii-padding` | With an ASCII padding, what `encode` requires holds for every input |

[`base32/proofs/Examples.antt`](base32/proofs/Examples.antt) has the examples of RFC 4648, in both of its alphabets, and
a refused text for each error, all computed from the definition. [`example`](example) has a function that reads a text
in one encoding and writes it in another, with a contract that the default tactic proves alone.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`base32/src`](base32/src), and the definition above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The time that a call takes depends on the data, since characters are read through a table. A program can still end
because it has no stack or heap left. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 325 | 259 | 1,394 |

Writing is the easier half: a group is eight symbols, and the proof follows the copy into the slice. Reading has to say
what the crate does at each wrong text, in the crate's order, and what it has written by then.

## Design

**Writing.** Group `j` of the bytes is five bytes from `5 * j`, with 0 past the end, and Nix's order reads them from the
end. Its eight symbols are computed with `/` and `%` by powers of two, which is the crate's arithmetic with shifts and
masks. The first `symbols` characters of the last group are copied, and the padding fills the rest.

**Reading.** `decoded_length` checks the length and counts the padding at the end. Each group of eight characters is
then read through the table, which gives 255 for a character with no symbol. The first such character stops the read,
with its place. The last group may hold bits past the last byte, and they have to be 0.

```mermaid
flowchart LR
    t["a text"] --> len["<b>decoded_length</b><br/>length, padding"]
    len -- "InvalidLength<br/>InvalidPadding" --> err["an error"]
    len --> room{"room?"}
    room -- "BufferTooSmall" --> err
    room --> g["<b>each group</b><br/>8 characters → 5 bytes"]
    g -- "InvalidSymbol<br/>place, character" --> err
    g --> x{"bits past<br/>the last byte"}
    x -- "Noncanonical" --> err
    x -- "0" --> ok["the bytes"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class len,g step
    class ok done
    class err bad
```

The port derives `Clone` and `Copy` for `Encoding`, writes the shifts as arithmetic, and has three small helpers that
the crate has inline: one step of `with_ignore_case`, the byte at a place in the order of the encoding, and the count of
padding from a place on. It adds `padding()`, which lets a caller check what `encode` requires.

## API

| Part | Available |
|:--|:--|
| Encodings | `RFC4648`, `RFC4648_NOPAD`, `RFC4648_LOWER`, `RFC4648_LOWER_NOPAD`, `RFC4648_HEX`, `RFC4648_HEX_NOPAD`, `RFC4648_HEX_LOWER`, `RFC4648_HEX_LOWER_NOPAD`, `CROCKFORD`, `Z`, `NIX` |
| Making one | `Encoding::new`, `with_symbol`, `with_ignore_case`, `with_padding`, `with_reversed`, `alphabet`, `padding` |
| Writing | `encoded_length`, `encode`, `encode_buf` |
| Reading | `decoded_length`, `decode`, `decode_buf` |
| `Error` | `InvalidSymbol`, `Noncanonical`, `InvalidLength`, `InvalidPadding`, `BufferTooSmall`, with `Clone`, `Copy`, `Debug`, `Display`, `PartialEq`, `Eq`, `std::error::Error` |

### What is missing

- A `no_std` build, and the crate's `alloc` feature: `encode` and `decode` are always there.
- A proof that decoding undoes encoding for every input. See the note at the top.
- Where the crate panics, on a character that isn't ASCII and on lengths near `usize::MAX`, the port has a `requires`,
  which the caller proves.

## Use it with an AI model

[`skills/base32-rattle`](skills/base32-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/base32-rattle
/plugin install base32-rattle@base32-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/base32-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a TOTP secret in RFC 4648 base 32, in either case and without padding, and prove which texts are refused.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`base32/src`](base32/src) | The code, with its contracts |
| [`base32/specs`](base32/specs) | The definition of the text, and laws for callers |
| [`base32/proofs`](base32/proofs) | The proofs, and the examples of RFC 4648 |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 96,561 cases, and compares each with what the Rust crate 1.0.0 gave: the status, the error
with its fields and its message, the size of the part that `Ok` gives, and the whole slice afterwards. They cover
fifteen encodings: the crate's eleven, and four made with `with_padding`, `with_ignore_case` and `with_reversed`. For
each there are the bytes of every length from 0 to 16 with three fillings, encoded, decoded back, and read into slices
too small, just right and too large; each text with one character changed and with one more or less; and 600 random
texts and byte strings. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `Encoding::new` enters each symbol one too high
- `with_symbol` reads the character as the next value
- `with_ignore_case` gives a symbol to the wrong upper-case letter
- `with_padding` forgets the padding
- `with_reversed` doesn't reverse
- `encoded_length` rounds the last group down
- `encode` pads with zero bytes
- `encode_buf` refuses a slice of just the right size
- `decoded_length` allows five padding characters
- `decoded_length` counts a byte too many in the last group
- `decode` takes the wrong bits for the third byte
- `decode_buf` wants a byte more room
- the count of padding stops a character early

Each time the build stopped with a goal that was open or false for some value, and made no executable. Bugs that the
build refused only because a proof no longer fit the code aren't counted.

</details>

## Benchmarks

One call, and the lower the better. The length is that of the bytes, with `RFC4648`. `Rust` is `base32` 1.0.0, compiled
by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too. Each
figure is the best of three runs of nine.

| Call | Length | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `encode` | 5 bytes | 46.2 ns | 70.5 ns | 73 ns |
| `encode_buf` | 5 bytes | 23.2 ns | 24.6 ns | 23.6 ns |
| `decode` | 5 bytes | 55.9 ns | 70.3 ns | 71.3 ns |
| `decode_buf` | 5 bytes | 35.4 ns | 35.8 ns | 35.8 ns |
| `encode` | 40 bytes | 189 ns | 155 ns | 156 ns |
| `encode_buf` | 40 bytes | 111 ns | 107 ns | 106 ns |
| `decode` | 40 bytes | 192 ns | 211 ns | 216 ns |
| `decode_buf` | 40 bytes | 145 ns | 183 ns | 183 ns |
| `encode` | 1 KiB | 2.74 µs | 2.57 µs | 2.6 µs |
| `encode_buf` | 1 KiB | 2.68 µs | 2.4 µs | 2.39 µs |
| `decode` | 1 KiB | 3.28 µs | 4.43 µs | 4.43 µs |
| `decode_buf` | 1 KiB | 3.2 µs | 4.33 µs | 4.34 µs |
| `encode` | 1 MiB | 2.78 ms | 2.58 ms | 2.58 ms |
| `encode_buf` | 1 MiB | 2.67 ms | 2.44 ms | 2.44 ms |
| `decode` | 1 MiB | 3.41 ms | 4.5 ms | 4.5 ms |
| `decode_buf` | 1 MiB | 3.34 ms | 4.47 ms | 4.45 ms |

Where this port is slower: encoding, from 40 bytes on, by 4 % to 22 % (1.1 times at 1 KiB and 1 MiB), with `encode`
and with `encode_buf`, against Rust with and without AVX2. It is faster at decoding, about 1.3 times from 1 KiB on, and
for 5 bytes with `encode` and `decode`. AVX2 changes nothing for the
Rust crate, whose loops don't use it. The machine was shared with other work while it ran.

## FAQ

**Why does a text with a wrong last character give `Noncanonical`?** The last group of a text can hold bits past the
last byte. If they aren't 0, two texts would stand for the same bytes, and the crate refuses all but one.

**Why does a bad text still change my slice?** `decode_buf` writes each group as it reads it, as in the crate, and stops
at the first bad one. The contract says exactly what the slice then holds. Throw it away after an error.

**Is it constant time?** No. Characters are read through a table indexed by the text, and the first bad one stops the
read. Don't use it for secrets where the time can be measured.

**Which of the crate's advisories does this rule out?** RustSec lists none for `base32`.

## Security

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/base32-rattle/security/advisories/new)
and not in a public issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The interface and the algorithm are those of the Rust crate
[`base32`](https://github.com/andreasots/base32) by the base32 developers, under MIT or Apache-2.0, whose notices are in
[`licenses/base32`](licenses/base32). [THIRD_PARTY.md](THIRD_PARTY.md) has the details.
