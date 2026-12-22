// Copyright 2026 The aes-gcm-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the ciphers. This file also compiles against the Rust crate `aes-gcm`, with which it compares: see README.md.

use crate::api::*;
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<40} {:>10}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let key = black_box([7u8; 32]);
    let nonce = black_box([9u8; 12]);
    let aad = black_box([3u8; 13]);
    let mut data = vec![1u8; 16384];
    let two = make(&key);

    println!("Aes256Gcm, encrypt_in_place_detached");
    for (name, len, rounds) in [
        ("  16 bytes", 16, 200_000),
        ("  64 bytes", 64, 200_000),
        ("  256 bytes", 256, 100_000),
        ("  1024 bytes", 1024, 50_000),
        ("  1500 bytes", 1500, 50_000),
        ("  16384 bytes", 16384, 4_000),
    ] {
        time!(name, rounds, {
            black_box(b_seal_d(&two, &nonce, &aad, black_box(&mut data[..len])));
        });
    }
    let mut buffer = data.clone();
    let tag = b_seal_d(&two, &nonce, &aad, &mut buffer[..1500]).unwrap();
    time!("decrypt_in_place_detached, refused, 1500 bytes", 50_000, {
        black_box(b_open_d(&two, &nonce, &aad, black_box(&mut data[..1500]), &tag));
    });
    let message = data[..1500].to_vec();
    time!("encrypt into a vector, 1500 bytes", 50_000, {
        black_box(b_seal(&two, &nonce, black_box(&message), &aad));
    });
    let sealed = b_seal(&two, &nonce, &message, &aad).unwrap();
    time!("decrypt into a vector, 1500 bytes", 50_000, {
        black_box(b_open(&two, &nonce, black_box(&sealed), &aad));
    });
    time!("Aes128Gcm, 1500 bytes", 50_000, {
        black_box(a_seal_d(&two, &nonce, &aad, black_box(&mut data[..1500])));
    });
    time!("Aes128Gcm, 16384 bytes", 4_000, {
        black_box(a_seal_d(&two, &nonce, &aad, black_box(&mut data[..])));
    });
    time!("new key, Aes256Gcm", 100_000, {
        black_box(make(black_box(&key)));
    });
    black_box(&data);
}
