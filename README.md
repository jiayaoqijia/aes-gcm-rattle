<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">aes-gcm-rattle</h1>

<p align="center">
  <strong>The authenticated cipher AES-GCM, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/RustCrypto/AEADs/tree/master/aes-gcm"><code>aes-gcm</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20aes--gcm%200.11.1-7%2C236%20cases-blue" alt="tested against aes-gcm 0.11.1: 7,236 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/AEADs/tree/master/aes-gcm"><img src="https://img.shields.io/badge/port%20of-aes--gcm-dea584?logo=rust&amp;logoColor=white" alt="port of: aes-gcm" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

Everything here is proved. The only parts of the crate that are left out are the other sizes of nonce and tag, AES-192,
and the traits of the crate `aead` ([What is missing](#what-is-missing)). Nothing is proved or measured about timing.

AES-GCM seals a message with a secret key of 16 or 32 bytes: it encrypts the text with AES in counter mode and appends
a tag of 16 bytes, which GHASH computes from the encrypted text and from additional data that stays readable. Opening
checks the tag first, and refuses a message that was changed. TLS, SSH, IPsec, disk encryption and many programs use
it, and most processors have instructions for it.

```rust
use aes_gcm::Aes256Gcm;

let key = [7u8; 32]; // a real one has to be random and secret
let nonce = [9u8; 12]; // never twice with the same key
let cipher = Aes256Gcm::new(&key);

// The encrypted text, and then the tag
let sealed = cipher.encrypt_payload(&nonce, b"attack at dawn", b"header").unwrap();
let opened = cipher.decrypt_payload(&nonce, &sealed, b"header").unwrap();
assert!(opened.as_slice() == b"attack at dawn");

// One bit changed, and the message is refused. The text stays as it was.
let mut text = *b"attack at dawn";
let tag = cipher.encrypt_in_place_detached(&nonce, b"header", &mut text).unwrap();
let mut changed = text;
changed[3] ^= 1;
assert!(cipher.decrypt_in_place_detached(&nonce, b"header", &mut changed, &tag).is_err());
assert!(cipher.decrypt_in_place_detached(&nonce, b"header", &mut text, &tag).is_ok());
assert!(text == *b"attack at dawn");
```

This is the function `readme` of [`example/src/main.rt`](example/src/main.rt), and `bazel run //example` runs it.

| Claim | Basis |
|:--|:--|
| Sealing gives the ciphertext and the tag of GCM-AE in NIST SP 800-38D, with the AES of FIPS 197, for every key, nonce, additional data and text that are short enough | **Proved** |
| Opening gives back what was sealed | **Proved** |
| Opening accepts only a message that is exactly the sealing of what it returns, under that key, nonce and additional data. Any other message is refused, and a buffer that is opened in place stays as it was | **Proved** |
| Nothing reads or writes memory that it shouldn't, nothing panics, and every call ends | **Proved**, for every input |
| It gives the same results as the Rust crate, in 7,236 cases with altered messages | **Tested** |
| It is 3 to 6 times slower than the Rust crate, which uses the processor's AES and carry-less multiply instructions | **Measured**, on one machine |
| AES and GHASH are hard to break, and the time doesn't depend on the key or the text | **No claim** |

**Related work.** [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/43cc3746b402e8f8d1c53a0adc402b763df2dcdb/crypto/aes_gcm),
of the same authors, proves AES-GCM with OpenSSL's interface, and this library uses its packages
([THIRD_PARTY.md](THIRD_PARTY.md)). This one has the interface of the Rust crate, and proves that only sealed messages
open.

## Features

- `Aes128Gcm` and `Aes256Gcm`, with the methods of the crate: into a new vector, in place in a vector, and in place
  with the tag apart.
- Texts of up to 2^36 - 32 bytes and additional data of up to 2^61 - 1 bytes, as in the crate and the standard.
- On every error the buffer stays as it was. In particular a buffer is never decrypted if its tag is wrong.
- AES works on 16 blocks at a time, bit by bit in AVX2 vectors and without tables. GHASH works on 8 blocks at a time.
- No `unsafe`, no axioms, and no part that is only tested.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs) with `cargo`, and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be
done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then check every proof, run the example, and compare with the Rust crate:

```bash
# Rattle, at the commit that this repository is proved with, and this repository beside it
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
git clone https://github.com/jiayaoqijia/aes-gcm-rattle.git
cd aes-gcm-rattle

# Every proof, and the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/aes-gcm.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/aes-gcm.txt
```

The first build also checks the proofs of Rattle's standard library, which takes about half an hour on 8 cores. This
library's own proofs take a few minutes.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "aes_gcm_rattle")
local_path_override(module_name = "aes_gcm_rattle", path = "../aes-gcm-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@aes_gcm_rattle//aes_gcm",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on
definitions on lists of numbers, which follow the standards:

| Definition | Follows |
|:--|:--|
| [`aes_core/specs/Fips.antt`](aes_core/specs/Fips.antt) | AES, sections 5.1 and 5.2 of [FIPS 197](https://csrc.nist.gov/pubs/fips/197/final) |
| [`ghash/specs/Nist.antt`](ghash/specs/Nist.antt) | GHASH, section 6.4 of [NIST SP 800-38D](https://csrc.nist.gov/pubs/sp/800/38/d/final) |
| [`gcm/specs/Nist.antt`](gcm/specs/Nist.antt) | GCTR, GCM-AE and GCM-AD, sections 5.2.1.1, 6 and 7 of SP 800-38D |
| [`aes_gcm/specs/Crate.antt`](aes_gcm/specs/Crate.antt) | What the crate's methods give: the sealed message, its opening, and which lengths fit |

The last one is short. This is most of it:

```
fits text aad = leb (length text) P_MAX && leb (length aad) A_MAX

seal key nonce aad plaintext =
    (gcm_ae (encrypt key) nonce plaintext aad).0 ++ (gcm_ae (encrypt key) nonce plaintext aad).1

unseal key nonce aad sealed =
    cond (ltb (length sealed) 16) none
      (cond (fits (take (length sealed - 16) sealed) aad)
        (gcm_ad (encrypt key) nonce (take (length sealed - 16) sealed) aad (drop (length sealed - 16) sealed))
        none)
```

```mermaid
flowchart LR
    src["<b>src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>specs</b><br/>the definitions of FIPS 197<br/>and SP 800-38D"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

For both ciphers, with `K` the key and `N` the nonce:

| Method | Promise |
|:--|:--|
| `new` | A cipher with this key. And: AES with this key gives blocks of 16 bytes, which the laws below need |
| `encrypt`, `encrypt_payload` | `Ok (seal K N aad text)` if `fits text aad`, and an error otherwise. `encrypt` has no additional data |
| `decrypt`, `decrypt_payload` | `Ok` of the plaintext if `unseal` gives one, and an error otherwise. And: if it gives `Ok p`, the message is `seal K N aad p` |
| `encrypt_in_place` | The vector becomes `seal K N aad text`; on an error it stays as it was |
| `decrypt_in_place` | The vector becomes what `unseal` gives; on an error it stays as it was. And: if it succeeds, the old vector is the sealing of the new one |
| `encrypt_in_place_detached` | The buffer becomes the ciphertext of GCM-AE, and its tag is returned |
| `decrypt_in_place_detached` | The buffer becomes the plaintext if the tag is GCM's tag of the buffer, and stays as it was otherwise |

Nothing else in these functions panics, and every call ends. Two laws in
[`aes_gcm/specs/Lemmas.antt`](aes_gcm/specs/Lemmas.antt) help callers: `unseal-seal` says that what is sealed opens,
and `unseal-authentic` that only what is sealed opens. [`example`](example) uses the first in a proof. The proof
checker also computes test vectors of the standards from the definitions:
[`gcm/proofs/Vectors.antt`](gcm/proofs/Vectors.antt) and [`ghash/proofs/Vectors.antt`](ghash/proofs/Vectors.antt).

RustSec has one advisory for this crate, [RUSTSEC-2023-0096](https://rustsec.org/advisories/RUSTSEC-2023-0096.html):
versions before 0.10.3 left the decrypted text in the buffer when the tag was wrong. The contract of
`decrypt_in_place_detached` rules that out here: on a refusal the buffer is what it was.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`aes_gcm/src`](aes_gcm/src), and the definitions above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

"Only a sealed message opens" is a statement about the definitions, not about cryptography. It says that whatever
`decrypt` accepts is exactly what `encrypt` would give for the returned text. Whether somebody without the key can
make such a message is the question of GCM's security, which is not proved here.

The proofs say nothing about how long a call takes, and so nothing about attacks that measure it. In the source, AES
has no tables, GHASH looks up its products inside vector registers, and branches and memory accesses depend only on
lengths and on whether the tag is right. That was neither proved nor measured for the program that comes out, and a
compiler may add branches. The proofs also don't say that a key is gone from memory after use. A program can still
end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Package | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `aes_gcm` | 181 | 212 | 341 |
| `gcm` | 154 | 219 | 695 |
| `ghash` | 211 | 125 | 1,756 |
| `aes_core` | 334 | 255 | 1,998 |
| `aes_sixteen` | 372 | 124 | 1,239 |
| `aes_ctr` | 49 | 29 | 339 |
| All | 1,301 | 964 | 6,368 |

The packages `aes_core`, `aes_ctr`, `aes_sixteen`, `ghash` and `gcm` come from openssl-rattle. New here is the package
`aes_gcm`. Most of its proofs are about opening: a refused message in a vector gets its tag back, and an accepted one
is a sealing, because GCTR with the same counter blocks undoes itself.

## Design

```mermaid
flowchart LR
    key["key"] --> new["<b>new</b><br/>expands the key,<br/>H = AES(0), tables of H"]
    new --> seal
    msg["nonce, text, aad"] --> seal["<b>seal</b><br/>J0 = nonce ‖ 0 0 0 1"]
    seal --> ctr["<b>AES in counter mode</b><br/>from inc32(J0),<br/>16 blocks at a time"]
    seal --> gh["<b>GHASH</b><br/>of aad, ciphertext and lengths,<br/>8 blocks at a time"]
    gh --> tag["tag = AES(J0) ⊕ GHASH"]
    ctr --> out["ciphertext ++ tag"]
    tag --> out
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class new,seal,ctr,gh,tag step
    class out done
```

A cipher keeps its key, the expanded key and the tables of the hash key H. Its invariant says that they belong
together, and so each method can name the key alone in its contract. All methods call the same few functions with the
key, which call `AES_GCM_seal` and `AES_GCM_open` of the package `gcm`. Opening checks the tag before it decrypts, and
compares all 16 bytes whatever they are. To open a vector in place, its last 16 bytes are cut off as the tag; if the
tag is wrong, they are appended again.

## API

| Part | Available |
|:--|:--|
| `Aes128Gcm`, `Aes256Gcm` | `new`, `encrypt`, `encrypt_payload`, `decrypt`, `decrypt_payload`, `encrypt_in_place`, `decrypt_in_place`, `encrypt_in_place_detached`, `decrypt_in_place_detached` |
| `Error` | A message was refused, or a text or the additional data is too long |

### What is missing

- `AesGcm` with other block ciphers, nonces of other sizes and shorter tags, and AES-192.
- The traits of the crate `aead` (`Aead`, `AeadInOut`, `KeyInit`), the type `Payload`, `Buffer` for other types than
  `Vec<u8>`, and the methods with two buffers (`_inout`).
- Making keys and nonces at random (`generate`, the features `getrandom` and `rand_core`), and erasing keys with
  `zeroize`.

### What differs

- The methods belong to the ciphers, and not to traits, so no trait has to be imported. Keys and nonces are arrays.
- The crate's `encrypt(&nonce, Payload { msg, aad })` is `encrypt_payload(&nonce, msg, aad)` here, and its
  `encrypt(&nonce, msg)` is `encrypt(&nonce, msg)`. The same holds for `decrypt`.
- The program needs AVX2, as every Rattle program does. The crate uses AES-NI and PCLMULQDQ where the processor has
  them, and this library uses neither.

## Use it with an AI model

[`skills/aes-gcm-rattle`](skills/aes-gcm-rattle/SKILL.md) is a skill for Claude Code and other tools
that read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each
method promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/aes-gcm-rattle
/plugin install aes-gcm-rattle@aes-gcm-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/aes-gcm-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Store these records encrypted with AES-256-GCM and a counter as the nonce, and prove that reading a record back
> gives the record that was stored.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`aes_gcm`](aes_gcm) | The interface of the crate, with its contracts, definitions and proofs |
| [`gcm`](gcm) | AES-GCM of SP 800-38D |
| [`ghash`](ghash) | GHASH |
| [`aes_core`](aes_core) | AES on one block, and its key schedule |
| [`aes_sixteen`](aes_sixteen) | AES on 16 blocks at a time |
| [`aes_ctr`](aes_ctr) | AES in counter mode |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

Each package has `src` for the code, `specs` for the definitions and `proofs` for the proofs.

## Tests

The proved program replays 7,236 cases, and compares what it gets with what the Rust crate 0.11.1 gave. A case has a
seed for the key and the nonce, a text, additional data, and two numbers, one for `Aes128Gcm` and one for `Aes256Gcm`.
Each number covers the sealed message, its opening, and the openings of altered messages: one bit changed in the text
or the tag, a message cut short, other additional data, another nonce and another key. A third of the cases each use
the methods into a vector, in place in a vector, and with the tag apart. The lengths are all up to 600, 4,095 to
4,097, 16 KiB, 1 MiB and 3 bytes, and 600 random ones up to 16 KiB. The additional data has up to 5,000 bytes. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `seal_detached` returns a tag of zeros on an error
- `open_detached` accepts a wrong tag
- `seal_vec` keeps 15 bytes of the tag
- `open_vec` refuses a message with an empty text
- `open_in_place` leaves out the tag after a refusal
- `seal_in_place` appends the tag twice
- `Aes128Gcm::new` keeps a key of zeros
- `Aes256Gcm::encrypt_payload` swaps the text and the additional data
- `Aes128Gcm::decrypt_payload` forgets the additional data
- `Aes256Gcm::decrypt_in_place_detached` forgets the additional data
- `Aes128Gcm::encrypt_in_place_detached` returns a tag of zeros
- `Aes256Gcm::decrypt_in_place` opens with the nonce of zeros
- the length check lets a text of 2^36 - 16 bytes through

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `aes-gcm` 0.11.1, compiled by rustc 1.97 with LTO. It looks for the processor's AES
and carry-less multiply instructions when it runs, and uses them. The last column lets the rest of the Rust program use
AVX2 too, as Rattle always does.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `encrypt_in_place_detached`, 16 bytes | 947 ns | 150 ns | **149 ns** |
| `encrypt_in_place_detached`, 64 bytes | 958 ns | **158 ns** | 164 ns |
| `encrypt_in_place_detached`, 256 bytes | 1.71 µs | **291 ns** | 313 ns |
| `encrypt_in_place_detached`, 1 KiB | 4.24 µs | **845 ns** | 893 ns |
| `encrypt_in_place_detached`, 1,500 bytes | 5.31 µs | **1.23 µs** | 1.28 µs |
| `encrypt_in_place_detached`, 16 KiB | 54.9 µs | **12.2 µs** | 12.4 µs |
| `decrypt_in_place_detached`, refusing 1,500 bytes | 2.12 µs | 756 ns | **699 ns** |
| `encrypt_payload`, 1,500 bytes | 5.45 µs | **1.40 µs** | 1.71 µs |
| `decrypt_payload`, 1,500 bytes | 5.43 µs | **1.31 µs** | 1.34 µs |
| `Aes128Gcm`, 1,500 bytes | 4.34 µs | 1.09 µs | **1.09 µs** |
| `Aes128Gcm`, 16 KiB | 44.3 µs | **10.4 µs** | 10.4 µs |
| `new`, `Aes256Gcm` | 9.35 µs | 322 ns | **302 ns** |

The rows are `Aes256Gcm` unless they say otherwise. The cipher is made once, and each call uses it. For 16 KiB that is
0.3 GB/s here and 1.3 GB/s in Rust. Here AES works on 16 blocks at a time, bit by bit in AVX2 vectors, and GHASH on 8
blocks at a time, as openssl-rattle has them: Rattle has no AES or carry-less multiply instructions yet. Making a
cipher expands the key and builds the tables of H, which is why `new` takes longer.

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Which nonce do I take?

One that never comes twice with the same key. If it does, whoever sees both messages learns the xor of their texts, and
can forge tags for that key. Count the messages. With random nonces of 12 bytes, the standard allows at most 2^32
messages per key. Nothing here checks it.

### What does "an altered message is refused" mean here?

`decrypt` gives a plaintext only if the message is exactly the sealing of that plaintext, with this key, nonce and
additional data. A message with a changed byte, a cut message, or one with other additional data is refused unless it
happens to be such a sealing too. That would mean a forged tag, which GCM makes very unlikely, but which isn't proved
impossible: no proof here is about cryptography.

### How long may a text be?

At most 2^36 - 32 bytes, nearly 64 GiB, and additional data at most 2^61 - 1 bytes, as in the crate. Those are the
limits of the standard.

### Why is it slower than the Rust crate?

The crate uses the processor's instructions for AES and for the multiplication in GHASH. Rattle has no way to call them
yet, so AES works bit by bit in vectors here, and GHASH looks up products in tables.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `aes-gcm` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //aes_gcm:aes_gcm.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/aes-gcm-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

aes-gcm-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

AES is by Joan Daemen and Vincent Rijmen, and GCM by David McGrew and John Viega. The interface follows
[`aes-gcm`](https://github.com/RustCrypto/AEADs/tree/master/aes-gcm), copyright 2019-2026 The RustCrypto Project
Developers, which is under the MIT or Apache-2.0 license, as you choose. The packages `aes_core`, `aes_ctr`,
`aes_sixteen`, `ghash` and `gcm` come from [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/43cc3746b402e8f8d1c53a0adc402b763df2dcdb),
whose code follows OpenSSL (Apache License 2.0). [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
