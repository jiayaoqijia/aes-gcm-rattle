// Copyright 2026 The aes-gcm-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

/// What `times.rs` uses, over the Rust crate.
mod api {
    use aes_gcm::aead::{Aead, AeadInPlace, KeyInit, Payload};
    use aes_gcm::{Aes128Gcm, Aes256Gcm};

    pub struct Two {
        a: Aes128Gcm,
        b: Aes256Gcm,
    }

    pub fn make(key: &[u8; 32]) -> Two {
        let half: [u8; 16] = key[..16].try_into().unwrap();
        Two { a: Aes128Gcm::new(&half.into()), b: Aes256Gcm::new(&(*key).into()) }
    }

    pub fn a_seal_d(two: &Two, nonce: &[u8; 12], aad: &[u8], buffer: &mut [u8]) -> Option<[u8; 16]> {
        two.a.encrypt_in_place_detached(&(*nonce).into(), aad, buffer).ok().map(|tag| tag.into())
    }

    pub fn b_seal_d(two: &Two, nonce: &[u8; 12], aad: &[u8], buffer: &mut [u8]) -> Option<[u8; 16]> {
        two.b.encrypt_in_place_detached(&(*nonce).into(), aad, buffer).ok().map(|tag| tag.into())
    }

    pub fn b_open_d(two: &Two, nonce: &[u8; 12], aad: &[u8], buffer: &mut [u8], tag: &[u8; 16]) -> bool {
        two.b.decrypt_in_place_detached(&(*nonce).into(), aad, buffer, &(*tag).into()).is_ok()
    }

    pub fn b_seal(two: &Two, nonce: &[u8; 12], msg: &[u8], aad: &[u8]) -> Option<Vec<u8>> {
        two.b.encrypt(&(*nonce).into(), Payload { msg, aad }).ok()
    }

    pub fn b_open(two: &Two, nonce: &[u8; 12], sealed: &[u8], aad: &[u8]) -> Option<Vec<u8>> {
        two.b.decrypt(&(*nonce).into(), Payload { msg: sealed, aad }).ok()
    }
}

fn main() {
    times::all();
}
