// Copyright 2026 The aes-gcm-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `aes-gcm` 0.11.1 gives.
//!
//! A line is `KIND KEY PATTERN SEED LENGTH AAD_LENGTH` and then the two numbers of `cases.rs`, all in base 10. KEY is
//! the seed of the key and the nonce, and PATTERN and SEED name the text (`bytes.rs`). The kinds are `v`, `p` and `d`,
//! as `cases.rs` says.

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

/// What `cases.rs` uses, over the Rust crate.
mod api {
    use aes_gcm::aead::{Aead, AeadInPlace, KeyInit, Payload};
    use aes_gcm::{Aes128Gcm, Aes256Gcm};

    fn short(nonce: &[u8; 24]) -> [u8; 12] {
        nonce[..12].try_into().unwrap()
    }

    fn half(key: &[u8; 32]) -> [u8; 16] {
        key[..16].try_into().unwrap()
    }

    fn whole(key: &[u8; 32]) -> [u8; 32] {
        *key
    }

    macro_rules! cipher {
        (
            $seal:ident, $open:ident, $seal_in:ident, $open_in:ident, $seal_d:ident, $open_d:ident, $cipher:ty, $k:ident
        ) => {
            pub fn $seal(key: &[u8; 32], nonce: &[u8; 24], msg: &[u8], aad: &[u8]) -> Option<Vec<u8>> {
                let cipher = <$cipher>::new(&$k(key).into());
                let n = short(nonce);
                if aad.is_empty() {
                    cipher.encrypt(&n.into(), msg).ok()
                } else {
                    cipher.encrypt(&n.into(), Payload { msg, aad }).ok()
                }
            }

            pub fn $open(key: &[u8; 32], nonce: &[u8; 24], sealed: &[u8], aad: &[u8]) -> Option<Vec<u8>> {
                let cipher = <$cipher>::new(&$k(key).into());
                let n = short(nonce);
                if aad.is_empty() {
                    cipher.decrypt(&n.into(), sealed).ok()
                } else {
                    cipher.decrypt(&n.into(), Payload { msg: sealed, aad }).ok()
                }
            }

            pub fn $seal_in(key: &[u8; 32], nonce: &[u8; 24], aad: &[u8], buffer: &mut Vec<u8>) -> bool {
                <$cipher>::new(&$k(key).into()).encrypt_in_place(&short(nonce).into(), aad, buffer).is_ok()
            }

            pub fn $open_in(key: &[u8; 32], nonce: &[u8; 24], aad: &[u8], buffer: &mut Vec<u8>) -> bool {
                <$cipher>::new(&$k(key).into()).decrypt_in_place(&short(nonce).into(), aad, buffer).is_ok()
            }

            pub fn $seal_d(key: &[u8; 32], nonce: &[u8; 24], aad: &[u8], buffer: &mut [u8]) -> Option<[u8; 16]> {
                let cipher = <$cipher>::new(&$k(key).into());
                cipher.encrypt_in_place_detached(&short(nonce).into(), aad, buffer).ok().map(|tag| tag.into())
            }

            pub fn $open_d(key: &[u8; 32], nonce: &[u8; 24], aad: &[u8], buffer: &mut [u8], tag: &[u8; 16]) -> bool {
                let cipher = <$cipher>::new(&$k(key).into());
                cipher.decrypt_in_place_detached(&short(nonce).into(), aad, buffer, &(*tag).into()).is_ok()
            }
        };
    }

    cipher!(a_seal, a_open, a_seal_in, a_open_in, a_seal_d, a_open_d, Aes128Gcm, half);
    cipher!(b_seal, b_open, b_seal_in, b_open_in, b_seal_d, b_open_d, Aes256Gcm, whole);
}

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261220 };

    let mut lengths: Vec<usize> = (0..=600).collect();
    lengths.extend([4095, 4096, 4097, 16384, (1 << 20) + 3]);
    for _ in 0..600 {
        let wide = random.next() % 15;
        lengths.push((random.next() % (1 << wide)) as usize);
    }
    for len in lengths {
        for kind in [b'v', b'p', b'd'] {
            for pattern in 2..4 {
                let (key, seed) = (random.next(), random.next());
                let alen = match random.next() % 4 {
                    0 => 0,
                    1 => (random.next() % 17) as usize,
                    2 => (random.next() % 300) as usize,
                    _ => (random.next() % 5000) as usize,
                };
                let digests = cases::digests(kind, key, pattern, seed, len, alen);
                write!(out, "{} {key} {pattern} {seed} {len} {alen}", kind as char).unwrap();
                for digest in digests {
                    write!(out, " {digest}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
