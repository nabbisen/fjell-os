# RFC-0.57-010: A signature covers the file and not a weak checksum of it

**Status:** Accepted — accepted 2026-12-29
**Milestone:** 0.57
**Ships in:** 0.57
**Order:** before the `0.57.0` candidate; independent of the others
**Author:** architect
**Errata:** closes **E-185**, which Gate 7 refuses a tag over while it is open.

## Why

`cargo xtask sign-bundle` is the tool the release checklist gives for signing a release archive. It does not sign the archive. It signs a checksum of it, and the checksum is FNV, whose own comment in the source says
*"not for security"*. FNV was made to find accidental differences quickly. It was never meant to stop someone who builds a second file on purpose with the same checksum, and such a file would pass our check with our signature.

**No release is affected.** No archive has been signed with the real key. That makes this the cheapest moment there will be to change it.

## The decisions

**D1 — the digest is SHA-256**, which `fjell-tools` already depends on.

**D2 — the format says so.** The schema number becomes 2 and the domain string changes with it. A file of schema 1 is refused, with a message that names the reason. Nothing reads both.

**D3 — a key's id is made with SHA-256 too**, since a person compares it by eye to know whose key it is.

**D4 — `verify-bundle-sig` prints the SHA-256 of the file and the key id it checked with**, so that a person can compare them with what was published.

**D5 — the registry's `publish` goes with `install`.** It copies a file into a folder, prints the same weak checksum as `bundle_digest`, and copies a signature without checking it. Nothing in the tree produces a bundle for
it, and the page about it says it is not available yet. RFC-0.57-009 removes `install`. A registry comes back with the update path in the forward plan.

**D6 — no FNV digest is used where someone could gain by forging it.** The dev team reads the other uses (`fjell-cap-manifest`, `fjell-config-sync`), and each either changes to SHA-256 or says beside it why a forged match would harm nothing.

## Acceptance criteria

1. The digest of a known file equals what `sha256sum` prints for it.
2. A changed byte in the file, the digest, the key id, the time or the signature makes verification fail. Each has a named test.
3. A schema 1 file is refused by name.
4. No page or help text names `publish` or `install`, apart from records. `v1-non-goals.md` no longer says a registry is provided.
5. The checklist's step 12b is run as written with a throwaway key, and its expected output is corrected to match.

## Amendment 1 — 2026-12-29

Written at acceptance, after reading the verifier and the two other uses of FNV. Where it differs from the text above, this amendment holds.

**A1 — D6 is decided, with no "or".** Both uses change to SHA-256. `fjell_cap_manifest::manifest_digest` documents itself as SHA-256, says it exists *"so a swapped manifest invalidates the bundle signature"*, and computes FNV: the
case D6 is about. `fjell-config-sync` calls its value *"a content hash"* and uses it to say which configuration is applied.

**A2 — the verifier checks everything it reads.** Today it reads neither the schema number nor the reserved byte, and it never compares the key id with the key it was given. The id must be the one made from `--pubkey`.

**A3 — `sign-bundle --key-id` is removed.** It lets a signature carry the id of another key. With A2 such a file could never verify.

**Criteria added**

6. A signature that names another key's id is refused, although the signature itself is good. So are an unknown schema and a reserved byte that is not zero.
7. No FNV digest remains in `crates/` or `tools/`, apart from the text in `fjell-repro-check` that refuses an old baseline.

**Noted at the review, 2026-12-29:** A1 gave `fjell-config-sync` a second dependency, and with that it was found that the CI gate RFC-v0.14-002 names for this was never written. Filed as **E-186**, closed.
