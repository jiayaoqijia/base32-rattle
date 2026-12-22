// Copyright 2026 The base32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes test cases with the answers of the Rust crate `base32` 1.0.0, one a line:
//
//     KIND ENCODING ROOM INPUT|STATUS A B OUT BUF
//
// KIND is `e` (encode), `b` (encode_buf), `l` (decoded_length), `d` (decode), `u` (decode_buf) or `m` (the message
// of decode's error). ENCODING is a number, as in `encoding` below. ROOM is the size of the slice, which starts
// filled with 0xAA. INPUT, OUT and BUF are hexadecimal, `-` for nothing. STATUS is 0 for `Ok`, else 1 InvalidSymbol
// (A offset, B symbol), 2 Noncanonical (A extra), 3 InvalidLength, 4 InvalidPadding, 5 BufferTooSmall (A expected).
// OUT is what `Ok` gives, BUF the whole slice afterwards.

use base32::{Encoding, Error};
use std::fmt::Write as _;
use std::io::Write as _;

const ENCODINGS: usize = 15;

fn encoding(i: usize) -> Encoding {
    match i {
        0 => base32::CROCKFORD,
        1 => base32::RFC4648_NOPAD,
        2 => base32::RFC4648,
        3 => base32::RFC4648_LOWER_NOPAD,
        4 => base32::RFC4648_LOWER,
        5 => base32::RFC4648_HEX_NOPAD,
        6 => base32::RFC4648_HEX,
        7 => base32::RFC4648_HEX_LOWER_NOPAD,
        8 => base32::RFC4648_HEX_LOWER,
        9 => base32::Z,
        10 => base32::NIX,
        11 => base32::NIX.with_padding(b'='),
        12 => base32::Z.with_ignore_case(),
        13 => base32::RFC4648_NOPAD.with_reversed().with_padding(b'#'),
        _ => base32::CROCKFORD.with_padding(b'*'),
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    let mut s = String::new();
    for b in bytes {
        write!(s, "{:02x}", b).unwrap();
    }
    s
}

fn status(e: &Error) -> (usize, usize, usize) {
    match *e {
        Error::InvalidSymbol { offset, symbol } => (1, offset, symbol as usize),
        Error::Noncanonical { extra } => (2, extra as usize, 0),
        Error::InvalidLength => (3, 0, 0),
        Error::InvalidPadding => (4, 0, 0),
        Error::BufferTooSmall { expected } => (5, expected, 0),
    }
}

fn answer(kind: u8, enc: &Encoding, room: usize, input: &[u8]) -> String {
    let mut buf = vec![0xaa_u8; room];
    let text = std::str::from_utf8(input).unwrap_or("");
    let (st, a, b, out) = match kind {
        b'e' => (0, 0, 0, enc.encode(input).into_bytes()),
        b'b' => match enc.encode_buf(input, &mut buf) {
            Ok(part) => (0, 0, 0, part.to_vec()),
            Err(e) => { let s = status(&e); (s.0, s.1, s.2, Vec::new()) }
        },
        b'l' => match enc.decoded_length(text) {
            Ok(n) => (0, n, 0, Vec::new()),
            Err(e) => { let s = status(&e); (s.0, s.1, s.2, Vec::new()) }
        },
        b'd' => match enc.decode(text) {
            Ok(bytes) => (0, 0, 0, bytes),
            Err(e) => { let s = status(&e); (s.0, s.1, s.2, Vec::new()) }
        },
        b'u' => match enc.decode_buf(text, &mut buf) {
            Ok(part) => (0, 0, 0, part.to_vec()),
            Err(e) => { let s = status(&e); (s.0, s.1, s.2, Vec::new()) }
        },
        _ => match enc.decode(text) {
            Ok(_) => (0, 0, 0, Vec::new()),
            Err(e) => { let s = status(&e); (s.0, s.1, s.2, e.to_string().into_bytes()) }
        },
    };
    format!("{} {} {} {} {}", st, a, b, hex(&out), hex(&buf))
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut rng = Rng(0x5eed_b32);
    let mut count = 0usize;
    let mut case = |out: &mut std::io::BufWriter<std::fs::File>, kind: u8, e: usize, room: usize, input: &[u8]| {
        let enc = encoding(e);
        writeln!(out, "{} {} {} {}|{}", kind as char, e, room, hex(input), answer(kind, &enc, room, input)).unwrap();
        count += 1;
    };
    let odd: &[u8] = b"=*#!-_ .\x7f\x01Il0Oo";
    for e in 0..ENCODINGS {
        let enc = encoding(e);
        let alphabet = enc.alphabet().to_vec();
        // Chosen: every length up to 16, bytes 0, 255 and counting, into slices of every useful size.
        for n in 0..=16usize {
            for fill in [0u8, 255, 1] {
                let input: Vec<u8> = (0..n).map(|i| if fill == 1 { (i * 37 + 11) as u8 } else { fill }).collect();
                let need = enc.encoded_length(n);
                case(&mut out, b'e', e, 0, &input);
                for room in [0, need.saturating_sub(1), need, need + 3] {
                    case(&mut out, b'b', e, room, &input);
                }
                let text = enc.encode(&input).into_bytes();
                for kind in [b'l', b'd', b'm'] {
                    case(&mut out, kind, e, 0, &text);
                }
                for room in [0, n.saturating_sub(1), n, n + 2] {
                    case(&mut out, b'u', e, room, &text);
                }
                // The same text with one character changed, and with one more or one less at the end.
                for i in 0..text.len() {
                    let mut t = text.clone();
                    t[i] = odd[(i + n) % odd.len()];
                    case(&mut out, b'u', e, n + 1, &t);
                    let mut t = text.clone();
                    t[i] = alphabet[(i * 7 + n) % 32];
                    case(&mut out, b'd', e, 0, &t);
                }
                let mut t = text.clone();
                t.push(alphabet[n % 32]);
                case(&mut out, b'd', e, 0, &t);
                if !text.is_empty() {
                    case(&mut out, b'd', e, 0, &text[..text.len() - 1]);
                    case(&mut out, b'l', e, 0, &text[..text.len() - 1]);
                }
            }
        }
        // Random: bytes of random lengths, their texts, and texts made of the alphabet and other characters.
        for _ in 0..600 {
            let n = rng.below(40) as usize;
            let input: Vec<u8> = (0..n).map(|_| rng.below(256) as u8).collect();
            case(&mut out, b'e', e, 0, &input);
            let text = enc.encode(&input).into_bytes();
            case(&mut out, b'd', e, 0, &text);
            let room = rng.below(n as u64 + 4) as usize;
            case(&mut out, b'u', e, room, &text);
            let len = rng.below(26) as usize;
            let t: Vec<u8> = (0..len)
                .map(|_| match rng.below(10) {
                    0 => odd[rng.below(odd.len() as u64) as usize],
                    1 => rng.below(128) as u8,
                    _ => alphabet[rng.below(32) as usize],
                })
                .collect();
            for kind in [b'l', b'd', b'm'] {
                case(&mut out, kind, e, 0, &t);
            }
            let room = rng.below(len as u64 + 2) as usize;
            case(&mut out, b'u', e, room, &t);
        }
    }
    drop(case);
    out.flush().unwrap();
    eprintln!("oracle: {} cases", count);
}
