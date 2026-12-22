// Copyright 2026 The aes-gcm-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

/// What `times.rs` uses, over the proved library.
mod api {
    use aes_gcm::{Aes128Gcm, Aes256Gcm, Error};

    pub struct Two {
        a: Aes128Gcm,
        b: Aes256Gcm,
    }

    pub fn make(key: &[u8; 32]) -> Two {
        let mut half = [0u8; 16];
        half.copy_from_slice(&key[..16]);
        Two { a: Aes128Gcm::new(&half), b: Aes256Gcm::new(key) }
    }

    fn some<T>(r: Result<T, Error>) -> Option<T> {
        match r {
            Ok(v) => Some(v),
            Err(_) => None,
        }
    }

    pub fn a_seal_d(two: &Two, nonce: &[u8; 12], aad: &[u8], buffer: &mut [u8]) -> Option<[u8; 16]> {
        some(two.a.encrypt_in_place_detached(nonce, aad, buffer))
    }

    pub fn b_seal_d(two: &Two, nonce: &[u8; 12], aad: &[u8], buffer: &mut [u8]) -> Option<[u8; 16]> {
        some(two.b.encrypt_in_place_detached(nonce, aad, buffer))
    }

    pub fn b_open_d(two: &Two, nonce: &[u8; 12], aad: &[u8], buffer: &mut [u8], tag: &[u8; 16]) -> bool {
        two.b.decrypt_in_place_detached(nonce, aad, buffer, tag).is_ok()
    }

    pub fn b_seal(two: &Two, nonce: &[u8; 12], msg: &[u8], aad: &[u8]) -> Option<Vec<u8>> {
        some(two.b.encrypt_payload(nonce, msg, aad))
    }

    pub fn b_open(two: &Two, nonce: &[u8; 12], sealed: &[u8], aad: &[u8]) -> Option<Vec<u8>> {
        some(two.b.decrypt_payload(nonce, sealed, aad))
    }
}

fn main() {
    times::all();
}
