---
name: base32-rattle
description: "Use base32-rattle, proved base 32 encoding and decoding for Rattle, with the encodings of the Rust crate `base32`: RFC 4648 and its hex and lower-case forms, Crockford, z-base-32, Nix, and any alphabet of 32 characters. Use when Rattle code (.rt files) writes or reads base 32 text, such as TOTP secrets, Nix hashes or onion addresses, when porting Rust code that uses the `base32` crate, or when a proof has to say what a base 32 text stands for."
license: GPL-3.0-only
---

# base32-rattle

Base 32 text, as the Rust crate `base32` 1.0.0 writes and reads it. An `Encoding` is an alphabet, the table that
reads it back, an optional padding character, and whether the bytes are taken from the end, as Nix does. Its
contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `base32-rattle`. If there is none, clone `https://github.com/jiayaoqijia/base32-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "base32_rattle")
   local_path_override(module_name = "base32_rattle", path = "../base32-rattle")
   ```

3. Add `"@base32_rattle//base32"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use base32::Error;

let text = base32::RFC4648.encode(b"foobar");                 // "MZXW6YTBOI======"
let bare = base32::RFC4648_NOPAD.encode(b"foobar");           // "MZXW6YTBOI"
let bytes = base32::RFC4648.decode("MZXW6YTBOI======");       // Ok(b"foobar".to_vec())
let loose = base32::CROCKFORD.decode("csqpyrkie8");           // Ok(b"foobar".to_vec()): either case, I and L as 1
let bad = base32::RFC4648.decode("MZXW6YTBOJ======");         // Err(Error::Noncanonical { extra: 64 })

let mut buf = [0u8; 16];
let part = base32::RFC4648.decode_buf("MZXW6YTBOI======", &mut buf);   // Ok(&mut buf[..6])
let mine = base32::Encoding::new(*b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567").with_padding(b'=');
```

- **The encodings**: `RFC4648`, `RFC4648_NOPAD`, `RFC4648_LOWER`, `RFC4648_LOWER_NOPAD`, `RFC4648_HEX`,
  `RFC4648_HEX_NOPAD`, `RFC4648_HEX_LOWER`, `RFC4648_HEX_LOWER_NOPAD`, `CROCKFORD`, `Z` and `NIX`.
- **Make one** with `Encoding::new(alphabet)`, then `with_symbol(c, v)`, `with_ignore_case()`, `with_padding(c)` and
  `with_reversed()`. The characters have to be ASCII: `new` and `with_symbol` require it, and `encode` requires an
  ASCII padding when it writes some.
- **The errors**: `InvalidSymbol { offset, symbol }`, `Noncanonical { extra }` (bits set past the last byte),
  `InvalidLength`, `InvalidPadding` and `BufferTooSmall { expected }`.
- **After an error, `decode_buf` has written the groups before the bad one.** Don't read the slice.

## Prove with it

`Rattle.base32.specs` has the definitions, on lists of bytes. The four fields of an `Encoding` are `alphabet`,
`inv_alphabet`, `padding` (an `Option ℕ`) and `reversed`:

| Word | Meaning |
|:--|:--|
| `encode alphabet padding reversed bytes` | The text of the bytes |
| `encoded_length padded n` | Its length |
| `decoded_length padding text` | `Ok` of the number of bytes, or `Err` of `InvalidLength` or `InvalidPadding` |
| `decode alphabet inv padding reversed room text` | `Ok` of the bytes, or `Err` of the error, for a slice of `room` bytes |
| `decode_vec alphabet inv padding reversed text` | What `decode` gives |
| `after alphabet inv padding reversed buf text` | What `decode_buf` leaves in the slice after an error |
| `table alphabet 32`, `cased inv 128` | What `new` and `with_ignore_case` make |

`base32::RFC4648.decode(text)` gives
`result ≡ decode_vec RFC4648.alphabet RFC4648.inv_alphabet RFC4648.padding RFC4648.reversed text.now`. In a contract,
take the encoding as a parameter, as the example does, and its fields are `enc.now.alphabet` and so on.

`Rattle.base32.specs.Lemmas` has laws for callers: `unquint-quint` (the five bytes of a group come back from its
eight symbols), `unpadded-refused` and `unpadded-size` (without padding, exactly the lengths that leave 1, 3 or 6 over
a multiple of 8 are refused), and `ascii-padding 61 n h`, which gives what `encode` requires for an ASCII padding such
as `=`. [`bench/proofs/Lib.antt`](../../bench/proofs/Lib.antt) uses it.
[`base32/proofs/Examples.antt`](../../base32/proofs/Examples.antt) has the texts of RFC 4648, computed from the
definition. It is for reading, not for importing: another crate gets such a fact about a known text by `refl` alone.
That decoding undoes encoding for every input is tested, and not proved.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
