# Security Advisory Process

**Read against the tree at:** 0.57

What happens between the report of a vulnerability and the release that repairs it. This page is the only place that says it: [`SECURITY.md`](https://github.com/nabbisen/fjell-os/blob/main/.github/SECURITY.md) and the release pages refer to it.

**Every time below is an aim, and not a guarantee.** Fjell OS is not at version 1.0, and it has one maintainer. A single person cannot promise a repair in 30 days when it may need a new design of the kernel.

**What the project does promise:** one place to report, an answer within a stated time, a decision on how serious it is, with the reason, and no public word from the project before there is a repair.

## 1. Reporting

**There is one way:** a private advisory on the repository, <https://github.com/nabbisen/fjell-os/security/advisories/new>. Only you and the maintainer can read it, and the repair is worked out there. There is no mail address.

Say which release or commit you used, which QEMU profile or board, and the configuration. Add the smallest example that shows the problem.

**Acknowledgement:** within **7 days** of the report. If you have heard nothing by then, write again in the same advisory.

## 2. How serious it is

This is decided against the [invariants](../identity/v1-direction.md#permanent-invariants) I1 to I8 and the [threat model](./threat-model-v1.md):

| Severity | Meaning |
|---|---|
| **Critical** | It breaks an invariant on every node, and an operator can do nothing about it |
| **High** | It breaks an invariant for an attacker who is realistic. An operator can do something, but it is not obvious what. **Or it lets one service, or somebody outside, stop a whole node** |
| **Medium** | It weakens one of several defences, or stops one service and not the node. What an operator has to do is simple |
| **Low** | It changes how something looks, or it needs an attacker who is not realistic |

**Severity decision:** within **14 days** of the report. You hear the reason, too. The times below begin with this decision. The report also gets a number, `FSAD-<year>-<number>`, in the order in which advisories are published.

## 3. The repair

| Severity | From the decision to a repaired release |
|---|---|
| Critical | 30 days |
| High | 60 days |
| Medium | 90 days |
| Low | The next regular release |

When one of these will be missed, you are told before the day comes, and why. The advisory says so too.

## 4. When it becomes public

We ask you not to speak about it in public until a repaired release exists. The time in the table is the longest that we ask you to wait. **If it passes without a repair, you are free to publish.**

The project publishes nothing before the repair is released: no issue, no commit message that describes the problem, no erratum.

### 4.1 Is there anybody to tell?

An advisory exists so that people who run the software can act. **Answer this question for each advisory again, from the facts, and write the answer with its date into the record.** It gets old: the first user outside the project changes it.

1. **Was a runnable image given out?** The source on crates.io and a tag are none. An image that starts, a signed release file, or a package in a distribution would be.
2. **Was the product placed on the market?** This is the term of the CRA, and what the law turns on.
3. **Does anybody build on the published crates?**

```
curl -s -H 'User-Agent: fjell-os-advisory-check (maintainer)' \
  https://crates.io/api/v1/crates/<name>/reverse_dependencies \
  | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d["meta"]["total"]); [print(v["crate"], v["num"]) for v in d.get("versions",[])]'
```

- Without the `User-Agent`, crates.io refuses, and the command fails with `Expecting value: line 1 column 1`.
- **Read the names, and not only the number.** The one crate that builds on `fjell-abi` is the project's own `fjell-os`.

**On 2026-12-30 all three answers were no.** A GitHub Release holds the text of the changelog and no file. The published crates are `fjell-os` and `fjell-abi`, and nobody outside the project builds on them.

## 5. The record

When an advisory becomes public, its record is added to [`advisories/`](./advisories/), with a line in the index there, in the same commit as its erratum. The file is named `FSAD-<year>-<number>.md`, and holds lines of the form `**Field:** value`:

| Field | Needed | Content |
|---|---|---|
| ID | yes | `FSAD-2026-001`, as in the name of the file |
| Severity | yes | `Critical`, `High`, `Medium` or `Low` |
| Reported | yes | `YYYY-MM-DD` |
| Disclosed | yes | `YYYY-MM-DD` |
| Affected | yes | The released versions, as tags: `0.20.0..0.31.0` |
| Fixed in | yes | **A tag that exists**, as `git tag` writes it: `0.32.0`, without a `v` |
| Reporter | yes | A name, or `anonymous` if the reporter wishes it |
| Description | yes | What an attacker can do, and under which conditions |
| Threat ref | yes | A threat of the threat model: `T13` |
| Mitigation | yes | What an operator can do before the update, or `none` |
| References | yes | The commit of the repair, its erratum, RFCs |
| Reproducer | yes | `available` or `withheld` |
| CVE | no | The number, when there is one. It often comes later |

The check `security-advisories` holds this form, the order of the numbers, the index, and that the tag in *Fixed in* exists. A record is kept up to date: the CVE is added, and the affected versions are corrected if a second report shows more of them.

## 6. Advisories and errata

An [erratum](https://github.com/nabbisen/fjell-os/blob/main/rfcs/ERRATA.md) is public at once. An advisory describes something that must not be public until it is repaired. So **no erratum is filed before the advisory is public.** Then both are published
together, the erratum is closed, and each names the other.

- **An operator** begins with the advisory: which versions, what to update to, what to do until then.
- **A maintainer** begins with the erratum: what was wrong, how it was found, what changed.

**When the project itself finds a defect,** it publishes an advisory if the defect is in something that a user gets as a release: the crates `fjell-os` and `fjell-abi`. A defect in any other code is an erratum only (decided by the owner on 2026-09-16, for E-046).
**This has to be decided again before the first image is given out**, because then every service is part of a release.

## 7. Advisories against dependencies

CI compares every `Cargo.lock` with the [RustSec database](https://github.com/rustsec/advisory-db), on every push and every week. A finding is an erratum like any other. To do the same on your machine:

```bash
cargo install cargo-audit --locked --version 0.22.2
.github/scripts/dependency-advisories.sh
```

Use the script, and not `cargo audit` alone. When `cargo audit` cannot reach the database, it uses an old copy and does not say so. The script refuses that.

**A green result says nothing about a node.** The two published crates, the kernel and the services use no crate from outside. Every outside crate belongs to the tools, the tests and the benchmarks on the host.

## 8. Releases

No release is made on a dependency check that nobody has read. The rule is in [Releasing a Version](../releasing/v0-release-cycle.md).
