// Copyright 2026 The base32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times encoding and decoding. This file also compiles against the Rust crate `base32`, with which it compares:
// see README.md.

use std::hint::black_box;
use std::time::Instant;

fn random(len: usize) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261222;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    data
}

// `len` is that of the bytes, also for decoding. `best` is the time of all rounds together.
fn report(name: &str, size: &str, best: u64, len: usize, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    let speed = (len * rounds) as u64 * 100 / best;
    println!(
        "{:<16} {:<8} {:>9}.{} ns {:>4}.{:02} GB/s",
        name, size, tenths / 10, tenths % 10, speed / 100, speed % 100
    );
}

const RUNS: usize = 9;

fn one(size: &str, len: usize, rounds: usize) {
    let data = random(len);
    let enc = base32::RFC4648;
    let text = enc.encode(&data);
    let mut chars: Vec<u8> = Vec::new();
    chars.resize(text.len(), 0);
    let mut bytes: Vec<u8> = Vec::new();
    bytes.resize(len, 0);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(enc.encode(black_box(&data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("encode", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(enc.encode_buf(black_box(&data), &mut chars).map(|r| r.len()));
            black_box(&chars);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("encode_buf", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(enc.decode(black_box(&text)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decode", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(enc.decode_buf(black_box(&text), &mut bytes).map(|r| r.len()));
            black_box(&bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decode_buf", size, best, len, rounds);
}

pub fn all() {
    // A first round, not reported, so that the processor is up to speed for the first line.
    let data = random(1024);
    let start = Instant::now();
    while start.elapsed().as_millis() < 500 {
        black_box(base32::RFC4648.encode(black_box(&data)));
    }
    one("5 bytes", 5, 1000000);
    one("40 bytes", 40, 1000000);
    one("1 KiB", 1024, 50000);
    one("1 MiB", 1048576, 50);
}
