# External Design — Semantic Streams & ABDD

**Read against the tree at:** 0.57

**ABDD**, *Accessible by Default and by Design*, is the main idea that sets Fjell OS apart. A service says *what is true*, *what happened* and *what can be done*, as
structured data. It never says how to show it. A **presentation**, outside the core, turns that into text, braille, speech, a simple screen or input for a machine.

| | |
|---|---|
| Requirements | §2.6, FR-SEM-001 to 005, FR-DEV-002, NFR-ACC-001 to 004 ([how far each is met](../requirements/requirements-status.md)) |
| Decided in | [ADR-0005](../adr/0005-semantic-stream-first.md), [ADR-v0.5-005](../adr/ADR-v0.5-005-proxy-text-no-input.md) |
| Design rules | [Semantic streams](../design-rules/semantic.md) |
| What does not exist yet, for a person | [Accessibility and inclusion](../releasing/v1-limitations.md#accessibility-and-inclusion--what-does-not-exist-yet) |
| Code | `crates/formats/fjell-semantic-format`, `crates/fjell-semantic-v1`, `crates/services/fjell-semantic-stream`, `crates/fjell-semantic-fanout`, the two `proxy-*` services |

## 1. Why it is built this way

- **Needs cannot be listed.** A system that branches on "visually impaired" or "elderly" fails everyone who was not on the list. Here the system knows no category. A new
  need is a new presentation, and the core does not change.
- **There is no graphics code to trust.** The core has no display stack, so nothing in it has to be verified for that.
- **The same system fits very different devices.** A robot without a display and an assistive device run the same core.
- **The base system spends no power on drawing.** So the same design serves long, low-power operation ([analysis](../requirements/requirements-analysis.md)).

## 2. What travels

Unix treats everything as a file. Fjell keeps the idea of one common form, and gives it meaning: **a service speaks in three kinds of message, and each kind says what it is.** This is principle §2.5 of the
[requirements](../requirements/requirements-definition.md).

| Node | Says | Holds |
|---|---|---|
| **State** | How something is now | A status, a summary, named facts |
| **Event** | That something happened | A result, a severity, what it is about, and the number of its audit record if there is one |
| **Intent** | What a person can do now | A kind, a severity, the possible actions, their consequences, when it expires |

An **action** in an intent says what it is called, which capability it needs, whether it can be undone, and whether it must be confirmed. The kinds of intent are
information, confirmation, warning, error recovery, action, inspection and export.

A text travels as an identifier and a fallback sentence. **No catalogue of texts exists, so every presentation shows the fallback sentence, in English.**

The node types are defined in `crates/formats/fjell-semantic-format`. The names that services may use are frozen in the [Semantic Catalog](../api/semantic-catalog.md)
(ADR-v0.5-004).

## 3. How it travels

1. A service publishes a node to `semantic-stream`, in parts of 32 bytes ([IPC](./ipc.md), section 4). The stream asks **who** publishes, by the image that the kernel names as the sender, and takes a publish only from its table (`init`, and `sample-service` as a demonstration); anybody else gets `PUBLISH_ERR`, and a line on the console says whom, once for each program. Each publisher has a buffer of its own for the parts. A message that is not whole and valid is refused.
2. `semantic-stream` keeps a queue of 8 KiB for each presentation.
3. A presentation **asks** for its next message, and is answered. Whoever publishes has its answer before any presentation is involved, so
   one that is missing, slow or has crashed stops nobody. **One that asks, and then does not wait for its wake-up, stops the stream** (row 68). When its queue is full, new messages for it are dropped, whatever their severity, and a line on the console says so.
4. When a presentation sends back a chosen action, the stream checks the rights that the action needs against **its own table**, by the image that the kernel says is
   asking. A presentation that is not in the table has none.

**Step 4 carries nothing out.** It answers allowed or refused, and no service receives the action. No person can choose one either: neither presentation has an input
(ADR-v0.5-005).

## 4. The presentations

| Presentation | Shows |
|---|---|
| `proxy-text` | Lines of text, with the severity or the status in words |
| `proxy-braille` | The same nodes as uncontracted braille cells. It follows a small rule set of its own (`crates/fjell-braille`), which is no braille standard and which no reader of braille has checked |

Both write to the console. Both decode the same bytes with the same code. No speech and no simplified presentation exists, and none that
adapts to one person by how that person reacts (*Personal Proxy*, FR-SEM-003).

## 5. The boundary to a presentation

A presentation is not trusted with authority. Being allowed to show an action is not being allowed to carry it out.

The founding design asks for more, for a presentation outside the node: that it can be authenticated, that each session has a capability of its own, and that every
message has a number, is protected against change and replay, and is recorded. **And that a request to act presents the capability that a person delegated, and not one
of the presentation's own.** None of this exists (row 49 of [Known Limitations](../releasing/v1-limitations.md#row-49)). It must exist before a presentation outside the node
is allowed.

**A presentation can lie to the person who reads it.** Nothing prevents that (threat T23 in the [threat model](../security/threat-model-v1.md)).

## 6. Limits today

| Limit | Row |
|---|---|
| A person cannot answer, choose, confirm or refuse anything | 8 |
| Two presentations, both text on a console | 8 |
| Only the boot is described. No running service publishes its state | 44 |
| A presentation can also write into the stream that it reads | 59 |
| A flood of messages can hide a critical one. ADR-v0.5-005 decided that this must not happen, and it is not built | 67 |
| No message is signed, numbered or protected against replay | 49 |
| Several rules about actions are not checked. They must be before a node accepts an answer from a person | [rules](../design-rules/semantic.md#actions) |
