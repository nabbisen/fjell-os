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
the gap is. A full log never silently loses a record, and a changed one is noticed. We have decided which denials are recorded.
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
*Its first question:* what chooses which system to start. Nothing does today.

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
Without it there is no release.

## What has been released

[`CHANGELOG.md`](CHANGELOG.md) has the latest releases, each with a link to its record. Older ones are in the
[history pages](docs/src/history/). The [roadmap up to 0.27](docs/src/history/roadmap-to-0.27.md) is kept there too.
