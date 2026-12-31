# Developer Handoff — RFC-0.57-010

**Governing RFC:** [RFC-0.57-010](../../accepted/RFC-0.57-010-a-signature-covers-the-file-and-not-a-weak-checksum-of-it.md)
**Milestone:** 0.57
**Status:** inherited from the governing RFC (Accepted, 0.57)
**Audience:** implementation model

**Finished.** The work was accepted on 2026-12-29. What follows is the order as it was given, and no task any more.

Accepted by the owner on 2026-12-29. Read Amendment 1. **Do it after RFC-0.57-009**, which removes `install` from the same file. It is independent of RFC-0.57-008.

| | |
|---|---|
| **Yours** | `sign_bundle.rs`, `registry.rs` (removed), help text, `fjell-cap-manifest`, `fjell-config-sync`, `sdk/bundle-publishing.md` with its sidebar entry and verdict row, `v1-non-goals.md` N4, the *Trust spine* section of `starfive-visionfive2.md`, the release checklist's expected output |
| **Not yours** | `rfcs/ERRATA.md`, `v1-limitations.md`, `v1-readiness.md`, `rfcs/done/`, `releases/`. Send me the wording. `v1-readiness.md` calls the registry **DONE**, and I will correct that row |

## Order of work

1. **The signature** (D1 to D4, A2, A3). Use the SHA-256 that `fjell-tools` already depends on.
2. **The two other digests** (A1). Use an implementation the workspace already has, and add no dependency. `manifest_digest` returns 16 bytes: give the full 32 if the format that carries it allows, and tell me what stops you if it does not.
3. **`publish` and the registry go** (D5). `bundle-publishing.md` has nothing else to say, so the page goes too. Check what links to it.
4. **The checklist**, step 12b, run as written with a throwaway key. **Do not touch the row that says when each step was last performed**: a throwaway key is not a performance of it.

## Take care

- **Use a throwaway key in a scratch directory outside the tree.** Do not look for or open a real key, and commit no key and no signature.
- Build the test for the wrong key id by signing correctly with a false id. A corrupted file would fail for another reason and prove nothing.
- The tests that exist flip a byte of the signature and of the file. Each field in criterion 2 needs its own test, and each must fail for its own reason: assert the message.

No boot path changes, so no QEMU run is needed: run the host tests, `consistency-check --all` and `abi-snapshot --verify`.

## Review — 2026-12-29: accepted

All seven criteria hold, and the RFC-0.57-009 follow-up is accepted with them. I compared the two ABI snapshots field by field: 666 items, nothing differs but the hash, and equal old hashes gave equal new ones.

**Your questions**

- **The second dependency of `fjell-config-sync` stands.** Widening the public SDK for one library is the change that is hard to take back. The gate that never existed is filed as E-186 (closed): when a document names a gate that is
  not in the tree, that is an erratum.
- **`manifest_digest` stays at 16 bytes.** A new bundle schema waits for the update path, when something builds a bundle.
- **The key id has no domain string.** Right: a person can check it with `sha256sum`.
- **The clippy findings in `sign_bundle.rs`:** leave them.

**Corrected by the architect, in the review commit**

- **A3 was still open by another way.** A key file stores its public key in clear beside the secret, and nothing binds the two. With another key's public key put in, `sign-bundle` signed under that key's id and exited 0. The public key is now
  made from the secret and compared, for both formats, with a test.
- `--pubkey` could panic on text that is not ASCII, and accepted `+a` as hex. It is refused.
- The VisionFive page said that the project signs the release archive today, and pointed to a public key that a release publishes. Neither has happened. It says so now.
- `v1-readiness.md`: the dev-harness and the registry are DEFERRED, as you proposed. E-185 is closed.

**Next:** RFC-0.57-008.
