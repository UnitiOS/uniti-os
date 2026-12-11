# Keys

Only **public** halves and certificates live here. No private key, passphrase, or secret ever enters this repository.

The chain of signatures and its format: [§5 of the specification](../specification/spec/5-technology.md#the-chain-of-signatures). Who holds which key, for now in software: [operations](../specification/implementation/4-operations.md#keys-and-releases) (D-385).

| File | What | Made by |
|---|---|---|
| `root.pub` | The root's public key — the only key every installation trusts | `make-root.sh` |
| `ci-preview-cert.pub` | CI's working key, certified by the root for `preview-build`, one year | `make-ci-key.sh` |
| `base-modules-cert.pub` | The key of the home of the base modules, certified for `base-modules` | `make-base-modules-key.sh` |
| `revoked.krl` | Keys the root has revoked, if any | — |

**The scripts are run by the system's owner, in their own terminal** — never by a coding agent. Each asks for its passphrase itself.

## The sheet

What is made and cannot be made again is written on the sheet when it is made (D-315). **The sheet is kept by the system's owner, outside every repository**: it names places and people. **Never a secret on it.** Its lines:

| Key | Fingerprint | Made on | Where each copy is kept | Who knows the passphrase | Valid until |
|---|---|---|---|---|---|
| Root | | | 1. … 2. … | | — |
| CI, preview builds | | | The CI service's secrets only | — | |
| Base modules | | | | | — |

**How to restore:** if CI's key is lost or leaked, make a new one with the root (`make-ci-key.sh`); if the key of the base modules is, the same with its script, and the root revokes the old one. **If the root is lost, nothing can replace it but a new installation of every server** — keep its two copies apart.
