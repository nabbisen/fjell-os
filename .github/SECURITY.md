# Security policy

Fjell OS is a capability-based microkernel: every authority a task holds is an
explicit, revocable capability, and the project's release evidence exists to
make that claim checkable. A report that shows authority being obtained,
retained, or exercised outside that model is the most valuable thing anyone can
send us, and it gets a real response.

## Reporting a vulnerability

If you believe you have found a security issue in Fjell OS:

1. **Do not file a public GitHub issue.** Public issues become indexable
   immediately and put other operators at risk.
2. **Open a [private security advisory](https://docs.github.com/en/code-security/security-advisories/guidance-on-reporting-and-writing/privately-reporting-a-security-vulnerability)**
   on the repository: https://github.com/nabbisen/fjell-os/security/advisories/new
3. Include enough information to reproduce: the release tag or commit, the
   QEMU profile or board, the configuration, and a minimal example.

## What you can expect

- An acknowledgement within 7 days. If you have heard nothing by then, follow
  up on the same advisory.
- A severity decision, with the reason, within 14 days of the report. The
  severity sets the target for a fix.
- A discussion of the timeline before any public disclosure.
- Credit in the changelog and security advisory unless you ask for anonymity.

The whole process — triage, severity, the disclosure timeline, and what the
project can and cannot promise as a single-maintainer project — is
[the Security Advisory Process](../docs/src/security/advisory-process.md).
Published advisories are listed in
[the advisory register](../docs/src/security/advisories/).

## Supported versions

Fjell OS is **pre-1.0 and single-maintainer**. In practice only the most recent
release receives fixes; there is no long-term-support line, no backport
commitment, and no stated end-of-life policy yet. This paragraph describes
current practice rather than a guarantee, and is stated plainly because an
implied commitment is worse than a small explicit one.

## What's in scope

The authoritative boundary is
[`docs/src/security/threat-model-v1.md`](../docs/src/security/threat-model-v1.md),
which says for each threat what defends against it, **and whether that holds
today**. Reports against any of them are in scope. In summary, that means:

- **Authority** — getting a capability that nobody gave, getting past the rules
  of `cap-broker`, using a capability whose lease was revoked, sending a message
  under another sender's name.
- **Isolation** — reaching a device or memory of another program, corrupting a
  trap frame, or an `unsafe` block that can be reached in a way its `SAFETY`
  comment does not justify.
- **Updates and keys** — going back to a replaced release, a changed bundle that
  still verifies, a forged signature, a build that the reproducibility check
  should have caught.
- **Evidence** — an event that leaves no record where the documentation says that
  it does, a gap in the audit log that nothing reports, a damaged store that is
  taken as good.
- **What a person is told** — a line, a screen or a presentation that says
  something false about the state of a node.

## Out of scope

The threat model records **8 threats v1.0 explicitly does not defend against**
(OS1–OS8), each with its rationale — among them side channels (timing, power,
EM), covert channels via audit-ring timing, a persistent physical adversary
with anti-tamper bypass, compromise of the build environment before signing,
and cryptographic break of Ed25519. These are documented non-claims, not
oversights; please read the rationale before reporting one.

Also out of scope:

- Findings that require already holding `TrustAnchorRoot` or host root (OS1,
  OS7).
- Findings that depend on the operator misusing an option documented as
  dangerous — see also T19, which covers operator mistake *within* authorised
  scope and **is** in scope.
- Best-practice nits on otherwise-safe code (please file a normal issue or PR).
- Vulnerabilities in upstream Rust crates — report those upstream, though we
  appreciate a heads-up. Nothing that runs on a node uses a crate from outside
  this repository, and neither do the two published crates. Only the tools on the
  host do. Published advisories against every crate in `Cargo.lock` are checked
  in CI.

## Known limitations

Before reporting, it is worth reading
[`docs/src/releasing/v1-limitations.md`](../docs/src/releasing/v1-limitations.md) and the
errata register [`rfcs/ERRATA.md`](../rfcs/ERRATA.md). The project
records what it knows is wrong, including gaps in its own verification
instruments. A limitation already recorded there is not a vulnerability report,
but a demonstration that one of them is *exploitable* very much is.
