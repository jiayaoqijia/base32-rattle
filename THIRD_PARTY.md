# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `base32`

Copyright (c) 2015 The base32 Developers, under the [MIT](licenses/base32/LICENSE-MIT) or
[Apache-2.0](licenses/base32/LICENSE-APACHE) license, as you choose. Its home is
[andreasots/base32](https://github.com/andreasots/base32).

| Files | Follow |
|:--|:--|
| `base32/src/lib.rt` | The interface of version 1.0.0: `Encoding` and its methods, the eleven encodings with their alphabets, `Error` with its variants and messages, and the order in which `decode` checks a text |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Proofs and files from other ports

The shape of `tests/vector_test`, `bench`, `example` and the documents, and the way the proofs treat a slice, are
adapted from [base16ct-rattle](https://github.com/jiayaoqijia/base16ct-rattle) and
[hex-rattle](https://github.com/jiayaoqijia/hex-rattle), which are under the same license and have the same authors.

## The definition

`base32/specs/Lib.antt` follows [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648) by S. Josefsson, sections 6 and 7,
and the crate for the alphabets that the RFC doesn't have: Douglas Crockford's
[Base32](https://www.crockford.com/base32.html), z-base-32 by Zooko Wilcox-O'Hearn, and that of Nix. It copies no text
from there. The examples of section 10 of the RFC are in `base32/proofs/Examples.antt`.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
