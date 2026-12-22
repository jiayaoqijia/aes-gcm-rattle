---
name: aes-gcm-rattle
description: "Use aes-gcm-rattle, the proved authenticated cipher AES-GCM (NIST SP 800-38D, with AES of FIPS 197) for Rattle. Use when Rattle code (.rt files) seals or opens messages with AES, uses `Aes128Gcm` or `Aes256Gcm`, when porting Rust code that uses the `aes-gcm` crate, or when a proof has to say what a sealed message is or that an altered one is refused."
license: GPL-3.0-only
---

# aes-gcm-rattle

AES-GCM of NIST SP 800-38D with the AES of FIPS 197, nonces of 12 bytes and tags of 16, with the methods of the Rust
crate `aes-gcm`. Their contracts are proved from the standards' definitions, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `aes-gcm-rattle`. If there is none, clone `https://github.com/jiayaoqijia/aes-gcm-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "aes_gcm_rattle")
   local_path_override(module_name = "aes_gcm_rattle", path = "../aes-gcm-rattle")
   ```

3. Add `"@aes_gcm_rattle//aes_gcm"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Before you use it

Tell the user about these, if they matter for the task:

- **A nonce must never come twice with the same key.** Nothing checks it. Count nonces up. With random nonces, the
  standard allows at most 2^32 messages per key.
- **"Only a sealed message opens" is about the definitions.** It doesn't prove that a tag is hard to forge.
- **Nothing is proved or measured about time, and keys aren't erased.** Nobody has audited the code.

## Call it

```rattle
use aes_gcm::{Aes128Gcm, Aes256Gcm, Error};

let cipher = Aes256Gcm::new(&key);                              // key: [u8; 32]; Aes128Gcm takes [u8; 16]
let sealed = cipher.encrypt_payload(&nonce, text, aad)?;        // nonce: [u8; 12]; ciphertext ++ tag
let text = cipher.decrypt_payload(&nonce, &sealed, aad)?;       // Err(Error) if anything was changed
let sealed = cipher.encrypt(&nonce, text)?;                     // no additional data

cipher.encrypt_in_place(&nonce, aad, &mut vec)?;                // vec: Vec<u8>, gets the tag appended
cipher.decrypt_in_place(&nonce, aad, &mut vec)?;                // unchanged on an error
let tag = cipher.encrypt_in_place_detached(&nonce, aad, &mut buf)?;     // buf: &mut [u8]
cipher.decrypt_in_place_detached(&nonce, aad, &mut buf, &tag)?;
```

- The crate's `encrypt(&nonce, Payload { msg, aad })` is `encrypt_payload(&nonce, msg, aad)` here.
- A text of more than 2^36 - 32 bytes, or additional data of more than 2^61 - 1 bytes, is refused with `Err(Error)`.
- `new` keeps the expanded key, so make a cipher once for many messages.
- The methods belong to the types, so no trait has to be imported.

## Prove with it

`Rattle.aes_gcm.specs` has the definitions, on lists of bytes. A contract sees a cipher as its key.

| Word | Meaning |
|:--|:--|
| `seal key nonce aad text` | The ciphertext and then the tag, as `encrypt` gives them |
| `unseal key nonce aad sealed` | `some text` if the message opens, else `none` |
| `gcm_ae (encrypt key) nonce text aad` | The pair of ciphertext and tag, SP 800-38D section 7.1 |
| `gcm_ad (encrypt key) nonce ciphertext aad tag` | `some text` if the tag is right, section 7.2 |
| `fits text aad` | `true` if the text has at most `P_MAX` = 2^36 - 32 bytes and `aad` at most `A_MAX` = 2^61 - 1 |
| `Blocks key` | AES with this key gives blocks of 16 bytes |

| After | The fact is |
|:--|:--|
| `Aes256Gcm::new(&key)` | `result ≡ key.now`, and `blocks`: `Blocks key.now` |
| `c.encrypt_payload(&n, text, aad)` | `sealed`: if `fits text aad ≡ true`, `result ≡ Ok (seal c n aad text)`. `refused`: otherwise `Err` |
| `c.decrypt_payload(&n, sealed, aad)` | `opened`: `elim (unseal c n aad sealed) [ some p ↦ result ≡ Ok p ∣ none ↦ result ≡ Err _ ]`. `authentic`: `result ≡ Ok p → sealed ≡ seal c n aad p` |

`Rattle.aes_gcm.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `unseal-seal key nonce aad text blocks fits` | What was sealed opens to the text |
| `unseal-authentic key nonce aad sealed text blocks opened` | What opens is a sealing |
| `same-is`, `length-tag` | Tags are compared by equality, and have 16 bytes |
| `fits-supported`, `supported-fits` | `fits` is the standard's `Supported`, for a nonce of 12 bytes |

Take `blocks` from the contract of `new`. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) proves that
sealing and then opening gives the text back, with `unseal-seal`. To use `opened`, show what `unseal` gives, and then
split on it with a lemma by clauses, as `opened-is` there does.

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
