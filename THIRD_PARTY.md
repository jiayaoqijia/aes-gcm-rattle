# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `aes-gcm`

Copyright 2019-2026 The RustCrypto Project Developers, under the [MIT](licenses/aes-gcm/LICENSE-MIT) or
[Apache-2.0](licenses/aes-gcm/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `aes_gcm/src` | The interface of version 0.11.1 and of the crate [`aead`](https://github.com/RustCrypto/traits) 0.6: the names, what each method does, which texts and additional data are too long (`P_MAX` and `A_MAX`), and that a buffer stays as it was on an error |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## openssl-rattle

The packages `aes_core`, `aes_ctr`, `aes_sixteen`, `ghash` and `gcm`, with their definitions and proofs, are copied
from [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/43cc3746b402e8f8d1c53a0adc402b763df2dcdb/crypto)
at commit `43cc374`, which is under the GPL-3.0 too. There `gcm` is called `aes_gcm`. Their files keep their notices:
the code of `aes_core`, `aes_ctr`, `ghash` and `gcm` is a modified port of OpenSSL's `crypto/aes/aes_core.c`,
`crypto/modes/ctr128.c` and `crypto/modes/gcm128.c`, copyright The OpenSSL Project Authors, under the
[Apache License 2.0](licenses/openssl/LICENSE).

Changed here: the package `aes_gcm` of openssl-rattle is called `gcm`, and its module names say so.
`gcm/specs/Law.antt` was `gcm/proofs/Law.antt`, so that the package `aes_gcm` can use its two lemmas. The rest is
unchanged, but for the paths in the files `BUILD.bazel`.

## The definitions

The definitions follow [FIPS 197](https://csrc.nist.gov/pubs/fips/197/final) and
[NIST SP 800-38D](https://csrc.nist.gov/pubs/sp/800/38/d/final), by the National Institute of Standards and
Technology. The proofs and `example/src/main.rt` have test cases of the GCM submission by David McGrew and John Viega.
AES is by Joan Daemen and Vincent Rijmen.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
