# The list of libraries

*(D-222, principle 1; D-304, point 3.)* Every library the code of Uniti OS uses directly, with its reason. The rules: [the implementation guide, libraries](docs/guide/1-technology.md#libraries) and [§4, code of others](specification/spec/4-cross-cutting.md#code-of-others--libraries).

| Rule | Here |
|---|---|
| **Versions locked** | `Cargo.lock` |
| **Sources copied into the repository** | `vendor/`, one folder per library and version; Cargo reads only from there (`.cargo/config.toml`) |
| **Licences, sources, advisories** | `cargo-deny` at every build (`deny.toml`) |
| **The waiting period** | **Seven days** from a version's publication (D-389), for every library pulled in, not only the direct ones. A version that fixes an advisory touching v1 may be taken sooner, its review saying so |
| **Every addition or update** | Reviewed by a separate session, by a fixed list ([the reviewer](.claude/agents/library-update-reviewer.md), D-329); its report attached to the request to merge |
| **Cryptography** | Only from a library: no primitive or protocol written anew (D-222, principle 4). A library of cryptography is marked in this list |
| **Notices** | MIT, Apache-2.0, and Unicode-3.0 ask that their notice travel with every copy. **A release carries the notices of every library built into it**, gathered from `vendor/` — the file `NOTICES`, written by `scripts/ci/notices.sh` at every build |

## In use — Rust

| Library | Version | Licence | Maintained by | Used by | Why | Not chosen |
|---|---|---|---|---|---|---|
| `sha2` — **cryptography** | 0.11.3 | MIT or Apache-2.0 | The RustCrypto project | The shared folder: C2, the module text; C1, the journal and the attachment store | The fingerprint of a module document is SHA-256 over its canonical form (D-61, D-369); the journal's chain is SHA-256 over each record (F-2). Of the RustCrypto project, the common implementation of SHA-2 in Rust | Writing SHA-256 ourselves — against "no cryptography of our own"; `ring` — larger, with code in C and assembly to build |
| `unicode-normalization` | 0.1.26 | MIT or Apache-2.0, and Unicode-3.0 for its tables | The unicode-rs project | C2, the module text | Text in a module document must be in the normal form NFC (principle 8, check `module.1`); the check needs Unicode's own tables | Copying Unicode's tables ourselves — a second copy to keep up with every version of Unicode |
| `rusqlite`, with SQLite built in (`bundled`) | 0.43.0 | MIT; SQLite itself public domain | The rusqlite project | C1, the value store and its register; the derived indexes; the waiting room of uploads | SQLite is decided for the kernel's storage (D-151); `rusqlite` is the common way to use it from Rust. SQLite's source is built into the program, so no SQLite of the machine is relied on, and its version is the one locked here. No default features of `rusqlite`. *Kept so:* a build never sets `LIBSQLITE3_SYS_USE_PKG_CONFIG`, which would link the machine's SQLite instead; `pkg-config` and `vcpkg` are built but never called | `sqlx` — asynchronous, larger, for many databases; using SQLite's C interface ourselves — unchecked code of our own |
| `num-bigint`, with `num-integer` | 0.5.1, 0.1.47 | MIT or Apache-2.0 | The rust-num project | C3, the values of formulas | Numbers in a rule are exact fractions (CALC-20), and their parts outgrow 64 bits: compound interest over 360 steps reaches about 1,300 digits. The common implementation of large whole numbers in Rust, the one measured by the first gate for Rust (D-129); `num-integer` gives the common factor that reduces a fraction | Writing the arithmetic of large numbers ourselves. `num-rational`, its type of fractions: our own is needed for the fast path of small numbers, and then nothing of it is left to use. `dashu-int`: about forty times less used, kept in one person's account; to be measured if reducing large fractions is ever too slow |
| `axum`, on `tokio` | 0.8.9, 1.54.2 | MIT | The Tokio project | C6, the doors in | The one edge of the network speaks HTTP (D-194, D-195): reading requests that anyone may send is no work to write ourselves. `tokio` is the asynchronous base the MCP library of the doors for agents stands on too, so the system has one (B-12). No default features: of `axum` only HTTP/1 and `tokio`; of `tokio` only the network and its runtime, to which `axum` adds its macros, timers, and synchronisation — no JSON of theirs, since the system's own reader is stricter | `hyper` alone — the same libraries below, and routing and limits of our own on top; `actix-web` — a runtime of its own beside `tokio`; a server of our own on the standard library, as the preview's address of health has — good for one address, not for what anyone sends |

**Pulled in by them**, each past the waiting period when taken: `block-buffer` 0.12.1, `cfg-if` 1.0.5, `cpufeatures` 0.3.1, `crypto-common` 0.2.2, `digest` 0.11.3, `hybrid-array` 0.4.15, `libc` 0.2.191 (by `sha2` on some processors only; by `tokio` always), `typenum` 1.20.1 (by `sha2`); `tinyvec` 1.13.3 (by `unicode-normalization`); `libsqlite3-sys` 0.40.0, `bitflags` 2.13.2, `fallible-iterator` 0.3.0, `fallible-streaming-iterator` 0.1.9, `smallvec` 1.16.6 (by `hyper` too), and to build SQLite `cc` 1.13.0, `find-msvc-tools` 0.1.17, `shlex` 2.0.1, `pkg-config` 0.3.34, `vcpkg` 0.2.15 (by `rusqlite`). `digest`, `block-buffer`, and `crypto-common` are parts of `sha2`'s project, so cryptography too. `block-buffer`, `cpufeatures`, and `hybrid-array` were held one version back, their newest being younger than seven days on 12 Dec 2026; `cc` and `find-msvc-tools` likewise on 13 Dec 2026, and `rusqlite` 0.44.0 not taken. `num-traits` 0.2.19, and `autocfg` 1.5.1 when building (by `num-bigint` and `num-integer`); `autocfg` held one version back, its newest being one day old on 15 Dec 2026. By `axum` and `tokio`, on 23 Dec 2026: `atomic-waker` 1.1.2, `axum-core` 0.5.6, `bytes` 1.12.2, `futures-core`, `futures-task`, and `futures-util` 0.3.34, `http` 1.6.0, `http-body` 1.1.0, `http-body-util` 0.1.5, `httparse` 1.10.1, `httpdate` 1.0.4, `hyper` 1.13.1, `hyper-util` 0.1.22, `itoa` 1.0.19, `matchit` 0.8.4, `memchr` 2.8.4, `mime` 0.3.18, `mio` 1.2.6, `percent-encoding` 2.3.2, `pin-project-lite` 0.2.19, `serde_core` 1.0.230, `slab` 0.4.12, `socket2` 0.6.7, `sync_wrapper` 1.0.3, `tower` 0.5.3, `tower-layer` and `tower-service` 0.3.3; when building, `tokio-macros` 2.7.2 with `proc-macro2` 1.0.107, `quote` 1.0.47, `syn` 3.0.10, `unicode-ident` 1.0.27. Locked and copied but not built on Linux, or not used: `serde_derive` 1.0.230, `wasi` 0.11.1, `windows-link` 0.2.1, `windows-sys` 0.61.2. `tokio` 1.55.0 not taken, being three days old. **`cargo-deny` does not check the waiting period: the reviewer does.**

## In use — the browser

Kept as files in `components/c14-web-shell/.yarn/`, each checked by the fingerprint in `yarn.lock` — `@esbuild/linux-x64` by the one in `scripts/ci/shell.sh`, for Yarn keeps none of a package made for one platform; no script of a package is run (D-388); `yarn npm audit` at every build. **The program of Yarn itself**, 4.19.0 (BSD-2-Clause), is `package/bin/yarn.js` of its npm package `@yarnpkg/cli-dist`, whose fingerprint is `sha512-jjv4NIPlz974CUxGIdQDuK7mRb1f26BFIdkCkuFcM/64LT9tTRVj7/UqEv9bcB8DKFvtUw680CVo71bEBsHjuA==`.

| Library | Version | Licence | Maintained by | Used by | Why | Not chosen |
|---|---|---|---|---|---|---|
| `react`, `react-dom` | 19.3.1 | MIT | The React Foundation | C14 | The web shell is of TypeScript and React (D-301) | — |
| `esbuild` — **builds only** | 0.28.2 | MIT | Evan Wallace | C14 | One tool makes the files the browser reads (B-12). Its program for Linux is a package of its own; the script that would replace a file at installing is not run, and not needed | Vite |
| `typescript`, taken as `tsc` — **checks only** | 6.0.3 | Apache-2.0; text in it under CC-BY-4.0, the W3C licence, and an older Unicode licence, **accepted for this tool alone** ([B-16](docs/decisions.md)) | Microsoft | C14 | Checks the types (B-12) | Version 7 ([B-15](docs/decisions.md)) |
| `@types/react`, `@types/react-dom` — **checks only** | 19.3.4, 19.3.0 | MIT | DefinitelyTyped | C14 | What React's parts take, for the checker | — |

**Pulled in by them:** `scheduler` 0.28.0 (by `react-dom`, in the browser too); `@esbuild/linux-x64` 0.28.2; `csstype` 3.2.4.

## Decided, not yet in use

Entered here by their decisions; each is added to the table above, with its review, when its first code is written.

| Library | Licence | Decision | For |
|---|---|---|---|
| `webauthn-rs` | MPL-2.0 — the named exception, used unmodified | D-300 | Passkeys (C7) |
| DuckDB | MIT | D-151 | Questions over many facts |
| The MCP library | — | D-195 | The door for agents (C6) |
| Typst | Apache-2.0 — named in the reviewer's list | D-302 | Documents to print |
| React Aria | Apache-2.0 | D-301 | The web shell, with its first part no element of HTML gives ([B-15](docs/decisions.md)) |
| A library to check OpenSSH signatures | Permissive | D-304, point 4 | Checking releases |
