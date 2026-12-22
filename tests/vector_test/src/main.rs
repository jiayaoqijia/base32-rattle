// Copyright 2026 The base32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use base32::{Encoding, Error};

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

// The number at `from`, and where the next field starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'|' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn digit(c: u8) -> u8 {
    if c <= b'9' { c - b'0' } else { c - b'a' + 10 }
}

// The bytes written in hexadecimal at `from`, and where the next field starts.
fn bytes(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut i = from;
    if i < data.len() && data[i] == b'-' {
        return (out, i + 2);
    }
    while i + 1 < data.len() && data[i] != b' ' && data[i] != b'|' && data[i] != b'\n' {
        out.push(digit(data[i]) * 16 + digit(data[i + 1]));
        i += 2;
    }
    (out, i + 1)
}

fn hex(bytes: &[u8]) -> Vec<u8> {
    let digits = b"0123456789abcdef";
    let mut out = Vec::new();
    if bytes.is_empty() {
        out.push(b'-');
    }
    for &b in bytes {
        out.push(digits[(b / 16) as usize]);
        out.push(digits[(b % 16) as usize]);
    }
    out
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

fn answer(kind: u8, enc: &Encoding, room: usize, input: &[u8]) -> Vec<u8> {
    let mut buf: Vec<u8> = vec![0xaa; room];
    let text = match std::str::from_utf8(input) {
        Ok(text) => text,
        Err(_) => "",
    };
    let (st, a, b, out) = match kind {
        b'e' => {
            let ascii = match enc.padding() {
                Some(p) => p < 128,
                None => true,
            };
            if ascii { (0, 0, 0, enc.encode(input).into_bytes()) } else { (9, 0, 0, Vec::new()) }
        }
        b'b' => match enc.encode_buf(input, &mut buf) {
            Ok(part) => (0, 0, 0, part.to_vec()),
            Err(e) => {
                let s = status(&e);
                (s.0, s.1, s.2, Vec::new())
            }
        },
        b'l' => match enc.decoded_length(text) {
            Ok(n) => (0, n, 0, Vec::new()),
            Err(e) => {
                let s = status(&e);
                (s.0, s.1, s.2, Vec::new())
            }
        },
        b'd' => match enc.decode(text) {
            Ok(bytes) => (0, 0, 0, bytes),
            Err(e) => {
                let s = status(&e);
                (s.0, s.1, s.2, Vec::new())
            }
        },
        b'u' => match enc.decode_buf(text, &mut buf) {
            Ok(part) => (0, 0, 0, part.to_vec()),
            Err(e) => {
                let s = status(&e);
                (s.0, s.1, s.2, Vec::new())
            }
        },
        _ => match enc.decode(text) {
            Ok(_) => (0, 0, 0, Vec::new()),
            Err(e) => {
                let s = status(&e);
                (s.0, s.1, s.2, format!("{}", e).into_bytes())
            }
        },
    };
    let mut line = format!("{} {} {} ", st, a, b).into_bytes();
    line.extend_from_slice(&hex(&out));
    line.push(b' ');
    line.extend_from_slice(&hex(&buf));
    line
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (e, next) = number(&data, from + 2);
        let (room, next) = number(&data, next);
        let (input, begin) = bytes(&data, next);
        let mut end = begin;
        while end < data.len() && data[end] != b'\n' {
            end += 1;
        }
        let got = answer(kind, &encoding(e), room, &input);
        if got.as_slice() == &data[begin..end] {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: the case at byte {}", from);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
