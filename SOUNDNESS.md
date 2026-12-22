# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

Every part of the library is proved. No part is only tested.

## What is proved

**Sealing gives what the standards define.** The ciphertext and the tag are those of GCM-AE in NIST SP 800-38D,
section 7.1, with the AES of FIPS 197 as the block cipher, a nonce of 12 bytes and a tag of 16, for every key,
nonce, additional data and text that are short enough: a text of at most 2^36 - 32 bytes and additional data of at
most 2^61 - 1 bytes, as in the crate. The contracts are in [`aes_gcm/src`](aes_gcm/src), and the definitions in the
folders `specs`.

**Opening gives back what was sealed** (`unseal-seal` in [`aes_gcm/specs/Lemmas.antt`](aes_gcm/specs/Lemmas.antt)).

**Opening accepts nothing else.** If `decrypt`, `decrypt_payload` or `decrypt_in_place` succeeds, the message was
exactly the sealing of the returned text, under the same key, nonce and additional data (`unseal-authentic`).
`decrypt_in_place_detached` succeeds only if the tag is the standard's tag of the buffer. A buffer that is refused
stays as it was, and is never decrypted.

**Texts and additional data that are too long are refused**, with an error and no change, and nothing else panics.
Every call ends.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Can somebody without the key forge a tag? | Nothing. The proofs say that only a sealing opens, not that a sealing is hard to make. That is the security of GHASH and AES, which many have studied, and which isn't proved here or in the standard |
| Is AES hard to break? | Nothing, as above |
| Is a nonce used twice with the same key? | Nothing checks it. If it happens, the xor of the two texts is open, and tags for that key can be forged |
| Does the time depend on the key or the text? | In the source, AES works on 16 blocks at a time without tables, GHASH looks up its products inside vector registers, and branches and memory accesses depend only on lengths and on whether the tag is right. Nothing about time is proved or measured, and a compiler may add branches that the source doesn't have |
| Is the key erased from memory? | No. The Rust crate can do that with its feature `zeroize` |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | The tests give the same results, with altered messages too. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** They follow FIPS 197 and SP 800-38D, and are a few pages in all. The proof checker computes
  test vectors from them: the files `Vectors.antt` in `gcm/proofs` and `ghash/proofs`.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library, with those
  of its vectors and of `Vec`.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check reused the caches of earlier builds on the same machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
