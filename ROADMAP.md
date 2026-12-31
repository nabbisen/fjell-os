# Where Fjell OS is going

**Forward plan affirmed by the owner:** 0.56.0, 2026-12-28

## What we are building

An operating system for a node that can answer for itself. An operator should be able to ask it:

1. **What are you running?**
2. **Who authorised it, and what happened?**
3. **How do I change it, or bring it back, safely?**

And the person asking may be reading a screen, reading braille or listening to speech. **None of these is fully answered today.**
The plan is the order in which they become true.

## Where it stands

| Question | True today | Not true yet |
|---|---|---|
| What are you running? | The kernel measures the service images it starts | Its own image is not measured, and the node verifies no signature on what it starts |
| Who authorised it, and what happened? | The kernel checks a capability for each protected operation, and records grants and revocations | The record lasts one boot, on the console. Most denials are not recorded |
| How do I change it, or bring it back? | A damaged store is refused, not overwritten. An interrupted boot-control write leaves a usable copy, and that is proved | **A node cannot be updated.** There is nothing to fall back to |
| Can the person attending it answer? | Two presentations, text and braille cells, both on a serial console | Nobody can answer the node through either |

[The limitations page](docs/src/releasing/v1-limitations.md) has the details, and it is the one to trust if the two differ.

## The order, and why

**Each step makes the next one safe.** No step has a date. Only the next one has a release.

**Now, 0.57: the documents say what is true.** No new function. Boot-control writes and their proof are done. The documentation is
read against the code.

**Step 1, next, 0.58: the node remembers what happened.** Audit records are kept on the disk and are there after a power cut.
*Why first:* every later step has to leave evidence, and today there is nowhere to leave it.
*Done when:* the power is cut in the middle of a write, and the next boot reads every record that was completed and says where
the gap is. A full log never silently loses a record, and a changed one is noticed. We have decided which denials are recorded, and
which privileged operations that succeed.
*Beside it, also 0.58: the display shows a failure that happens after startup.* In 0.57 the display's report ends when startup does, and it says so.
*Done when:* a service fails its health check after startup and both presentations show it, and a stuck display cannot delay the decision to roll back.

**Step 2: services can pass large data safely.** Today it moves 32 bytes at a time, by a method we call a workaround.
*Why here:* a service that verifies or writes a system image has to receive one.
*Done when:* one service can hand another a region of memory, exactly one of them holds it at any moment, and it can be taken back.

**Step 3: the node verifies what it runs.** The release and its policy are checked against a signature, with real cryptography
in place of the development stand-in. The kernel's own image is measured.
*Why before updates:* an update is only as safe as the check it has to pass.
*Done when:* a changed image is refused and the refusal is recorded, and the attestation reports those checks as performed.
*Its limit:* until there is hardware to vouch for the kernel, a node can report its own kernel but cannot prove it.

**Step 4: the node can be updated, and can go back.** From a local disk first, not from a network.
*Why before the network:* a node that can be reached but cannot go back is the dangerous order.
*Done when:* a new system is written beside the running one, verified, started and confirmed. A failed one returns to the last good
system with no operator. The power can be cut at any point.
*Its first questions:* what chooses which system to start (nothing does today), and when a node may run an older release again
(the old decisions do not agree).

**Step 5: the node can be reached.** Packets first, then an authenticated channel, then evidence going out and updates coming in.
*Done when:* an operator elsewhere can ask the three questions and check the answers.

**Beside these steps: the person attending the node can answer it.** The decision comes first, and waits for none of the steps: how can a
person's answer reach the system without bypassing its capability rules? It has been owed since 0.33. We build it after we decide it.

**Later, not ordered:** real hardware, more than one processor, a hardware root of trust, speech and simplified presentations.
Real hardware stays at v2 or later.

## What stays fixed

- **v1.0 is not in view**, and new function comes before it. *(Owner, 2026-07-30.)*
- **The network is in view.** *(Owner, 2026-11-15.)*
- **Safe, robust and carefully considered, over quick or cheap**, and nothing that misleads the people who use it. *(Owner.)*
- **What Fjell will not become** is in [the requirements](docs/src/requirements/requirements-definition.md), section 4.

## How this plan is kept

At each release the owner is asked whether the plan still holds. The line at the top records that answer, and nobody else changes it.
Without it there is no release. A check fails when that line is older than the latest release. It knows the plan's age. It does not know whether the plan is good, or who wrote the line.

## What has been released

Every release that has a record is a row: its date and what it was about, from its heading in the changelog, and a link to the record. Releases older than the last row have no record.

| Version | Date | What it was about |
|---|---|---|
| [0.56.0](releases/0.56.0.md) | 2026-12-27 | The boot-control block carries a change into the next boot, and an Implemented RFC's evidence is no longer something a later run can rewrite |
| [0.55.0](releases/0.55.0.md) | 2026-12-07 | The boot reads the boot-control block before it writes one, and the cut stops being a thing the repository assigns |
| [0.54.0](releases/0.54.0.md) | 2026-12-04 | The boot reads the store before it formats it, and three of the architect's requirements were wrong |
| [0.53.0](releases/0.53.0.md) | 2026-12-03 | The store can be read back, and the seven documents that said it always could |
| [0.52.0](releases/0.52.0.md) | 2026-12-01 | The guides, the figures, and two bounds removed |
| [0.51.0](releases/0.51.0.md) | 2026-11-30 | A task the system can bring back |
| [0.50.0](releases/0.50.0.md) | 2026-11-27 | The project's account of itself, checked against itself |
| [0.49.0](releases/0.49.0.md) | 2026-11-26 | A task the system can stop, and an ABI that promises only what it does |
| [0.48.0](releases/0.48.0.md) | 2026-11-25 | Authority that can be taken back, and an audit that can see |
| [0.47.0](releases/0.47.0.md) | 2026-11-23 | The project stops claiming authority it does not enforce |
| [0.46.0](releases/0.46.0.md) | 2026-11-21 | The kernel stops taking its most privileged client's word for it |
| [0.45.0](releases/0.45.0.md) | 2026-11-19 | A status that says `Implemented` now has to show it |
| [0.44.0](releases/0.44.0.md) | 2026-11-15 | What a declaration claims, something now compares |
| [0.43.0](releases/0.43.0.md) | 2026-11-12 | The instruments check what they claim, and a driver stops claiming |
| [0.42.0](releases/0.42.0.md) | 2026-11-11 | A clock, a sector, and a right — and four instruments that were not watching |
| [0.41.0](releases/0.41.0.md) | 2026-11-09 | The audit trail reaches someone, and says when it did not |
| [0.40.0](releases/0.40.0.md) | 2026-10-29 | The record stops asserting what never happened |
| [0.39.0](releases/0.39.0.md) | 2026-10-28 | The chain says who, the head can be read, and two memory defects close |
| [0.38.0](releases/0.38.0.md) | 2026-10-24 | The measurement chain measures something, and three authority gaps close |
| [0.37.0](releases/0.37.0.md) | 2026-10-19 | A bundle gets asked for and produced |
| [0.36.0](releases/0.36.0.md) | 2026-10-17 | A field must say what it is |
| [0.35.0](releases/0.35.0.md) | 2026-10-15 | The capabilities the update path never had |
| [0.34.0](releases/0.34.0.md) | 2026-10-13 | A word that claims an authority it does not carry |
| [0.33.0](releases/0.33.0.md) | 2026-10-13 | A boot control that controls boot |
| [0.32.0](releases/0.32.0.md) | 2026-09-16 | Things that claimed to exist |
| [0.31.0](releases/0.31.0.md) | 2026-09-13 | The checks that had never run |
| [0.30.0](releases/0.30.0.md) | 2026-09-10 | The instruments that decide whether a release may happen were themselves unchecked |
| [0.29.0](releases/0.29.0.md) | 2026-09-09 | The checks start checking |
| [0.28.0](releases/0.28.0.md) | 2026-09-08 | Five lines, and every one found something bigger than its own subject |
| [0.27.0](releases/0.27.0.md) | 2026-09-05 | The documents start being checked |
| [0.26.0](releases/0.26.0.md) | 2026-08-27 | One scheduler bug, and the three assumptions it was holding up |
| [0.25.0](releases/0.25.0.md) | 2026-08-16 | The external interrupt plane; the project accepts input |
| [0.24.0](releases/0.24.0.md) | 2026-08-03 | The instruments audited, and the ones that lied repaired |
| [0.23.0](releases/0.23.0.md) | 2026-08-01 | Semantic plane live; milestone markers by identity |
| [0.22.0](releases/0.22.0.md) | 2026-07-31 | Gate integrity |
| [0.21.3](releases/0.21.3.md) | 2026-07-30 | Build restoration and as-built reconciliation |

[`CHANGELOG.md`](CHANGELOG.md) has the latest releases, each with a link to its record. Older ones are in the
[history pages](docs/src/history/). The [roadmap up to 0.27](docs/src/history/roadmap-to-0.27.md) is kept there too.
