# Releasing Version 1.0.0

**Read against the tree at:** 0.57

**1.0.0 goes through [Releasing a Version](./v0-release-cycle.md) like every other version. This page holds what comes in addition:** a rehearsal, a key that is used for nothing else, a signed report, and a signed archive. Decided in RFC-v0.15-003.

When 1.0.0 comes is the owner's decision, and the owner alone applies its tag ([DEC-002](../history/handoff-0.21.2/decision-log.md)). [Readiness for 1.0](./v1-readiness.md#what-10-means) says what has to be true first, and what 1.0 must not claim.

**Every command must print what stands below it.** If it does not, the step has failed, and the release waits.

> **Until 0.57 this page was a second checklist, and stood in place of the normal one.** It asked for less: it told nobody to have the candidate reviewed, to read CI, to compare the pages with the code, or to look at the age of the toolchain. Its own copies of the checks kept going out of date.
> Now there is one procedure, and 1.0.0 adds to it (RFC-0.57-002, Amendment 10). The old text is [a record](../history/release-checklist-record-to-0.57.md).

## What has been done so far

| Step | Last exercised at | Locator | Note |
|---|---|---|---|
| 1 | never | — | There has been no candidate for 1.0.0 |
| 2 | never | — | There has been no candidate for 1.0.0 |
| 3 | never | — | 1.0.0 is not released |
| 4 | never | — | 1.0.0 is not released |
| 5 | never | — | 1.0.0 is not released |
| 6 | never | [0.55.0: nothing was signed or attached](https://github.com/nabbisen/fjell-os/blob/main/releases/0.55.0.md#step-12b-was-not-performed-and-the-procedure-said-it-already-had-been); [0.47.0: the commands, tried with a throwaway key](https://github.com/nabbisen/fjell-os/blob/main/releases/0.47.0.md#the-four-small-items) | No archive was ever signed with the real key, and no Release has a file. The key is kept offline, so this is the owner's step |

An answer is `never`, or the release whose own record says that the step was done as it is written here, with a link to a heading that names the step. **No version below 1.0.0 can stand here:** the same command in another release is not this step. The check `procedure-exercised` wants a row for
every step and follows every link. It cannot tell whether an answer is true.

## The key for 1.0

- **It is made for 1.0 and signs nothing else.** The key for daily work is another one.
- **It is kept on a machine that takes no part in CI**, and the owner signs with it. If CI held it, attaching the archive would be easier, and the key would be worth nothing.
- It is used in steps 3 and 6 only.
- **It is never made with `--insecure-plaintext`.** That option writes the secret into the file as it is, and is for tests only.
- **How it is replaced is written down before it is used.** RFC-v0.15-003 asks for a page on that, and **the page does not exist yet**.

Make it on that machine. The first line asks for a passphrase and does not show it. The file is encrypted with it, and nobody can open the file without it:

```bash
read -rs FJELL_KEY_PASSPHRASE && export FJELL_KEY_PASSPHRASE

cargo xtask key gen --out /path/to/v1.0-release.key
# Expected: key gen: wrote key to /path/to/v1.0-release.key (mode 0600: only its owner can read it)
#           key gen: public key = <64 hex: publish this>
#           key gen: key_id     = <32 hex: publish this, too>
#           key gen: encrypted at rest (FJK2, Argon2id + AES-256-GCM)
```

**If the last line says `plaintext key`, delete the file and begin again.**

`key gen` stops with `already exists` when the path is taken: it does not write over a key. Choose another path, or remove the old file yourself if you are sure.

## Step 1 — Rehearse

**Go through this page once with a candidate, from step 2 to step 6, before 1.0.0 itself.** Use a key that was made for the rehearsal, and leave out step 4: a tag publishes. Throw away what comes out, and commit a record of what went wrong. Then begin again, for the release.

## Step 2 — Three more checks

```bash
rustc --version | grep "1.100.0"
# Expected: a line that contains "1.100.0"

cargo xtask two-build-check
# Expected: fjell-repro-check: PASS (34 artefacts identical)

cargo xtask bench --check
# Expected: [bench] PASS: <n> metric(s) compared, 0 regression(s), <m> improvement(s)
```

CI makes the two builds as well, on another machine. The [benchmarks](../perf/baseline.md) can only be compared on the machine whose numbers were recorded, with nothing else running.

## Step 3 — Sign the trust report

```bash
cargo xtask trust-report --out docs/src/releasing/v1.0.0/trust-report.txt
# Expected: [trust-report] written to docs/src/releasing/v1.0.0/trust-report.txt

cargo xtask sign-bundle \
    --bundle docs/src/releasing/v1.0.0/trust-report.txt \
    --key    /path/to/v1.0-release.key \
    --out    docs/src/releasing/v1.0.0/trust-report.txt.sig
```

Commit both files before the tag, so that the tag names them. The passphrase of the key comes from `FJELL_KEY_PASSPHRASE`.

## Step 4 — Tag

[As for every version](./v0-release-cycle.md#before-the-tag--re-read-the-cratesio-landing-page), except that the owner does it. The tag is `1.0.0`, without a `v`. The archive has one in its name, `fjell-os-v1.0.0.tar.gz`. Both are right.

## Step 5 — Make the archive

**From the tag, and from nothing else.** Git writes the archive from the commit that is checked out, so a file that only lies in the folder cannot get in, and a tracked file that is changed makes the command refuse. Check out the tag first:

```bash
git checkout 1.0.0

cargo xtask package-release
# Expected: package-release: wrote fjell-os-v1.0.0.tar.gz (<size>)
#           package-release: commit <40 hex>, tag 1.0.0
```

**If the last line says *this is not a release*, stop:** the commit has no tag `1.0.0`, and the archive is named with a hash so that nobody takes it for the release.

## Step 6 — Sign the archive, and attach it

```bash
cargo xtask sign-bundle \
    --bundle fjell-os-v1.0.0.tar.gz \
    --key    /path/to/v1.0-release.key \
    --out    fjell-os-v1.0.0.tar.gz.sig
# Expected: sign-bundle: wrote 128 bytes to fjell-os-v1.0.0.tar.gz.sig
#           sign-bundle: sha256 = <64 hex: what `sha256sum fjell-os-v1.0.0.tar.gz` prints>
#           sign-bundle: key_id = <32 hex: what `cargo xtask key show --in <key>` prints as key_id>

cargo xtask verify-bundle-sig \
    --bundle fjell-os-v1.0.0.tar.gz \
    --sig    fjell-os-v1.0.0.tar.gz.sig \
    --pubkey <64-hex public key>
# Expected: verify-bundle-sig: PASS
#           verify-bundle-sig: sha256 = <the same 64 hex>
#           verify-bundle-sig: key_id = <the same 32 hex>

gh release upload 1.0.0 fjell-os-v1.0.0.tar.gz fjell-os-v1.0.0.tar.gz.sig
```

The signature is made over the SHA-256 of the file. The two printed lines are for a person: compare the first with `sha256sum` of the archive that you hold, and the second with the key that you trust.

| When it refuses, it says | What that means |
|---|---|
| `FAIL — the file is not the one that was signed` | The archive was changed, or it is another one |
| `FAIL — the signature names key id …, and the public key given has key id …` | Somebody else signed it, or you gave another key |
| `FAIL — schema 1 is refused` | The signature is of the kind from before 0.57, which did not cover the whole file |
