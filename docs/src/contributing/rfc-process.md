# RFC Process

**Read against the tree at:** 0.57

An RFC records one decision: what is wrong, what will be done about it, and why. It is written **before** the change, so that people discuss a page and not finished code.

## When you need one

| Your change | An RFC? |
|---|---|
| Clearer words, a new test, or a repair after which the code does what its design says | No |
| How the system behaves, an interface, a format, a design rule, or what a release needs | **Yes** |
| You are not sure | Ask in the issue. A maintainer tells you, and helps you to write it |

## The way of an RFC

The folder says where an RFC stands. The `Status` line in the file says the same.

| Folder | Status | What it means |
|---|---|---|
| `rfcs/proposed/` | `Proposed` | It is discussed, and can still change. **Nobody builds it yet** |
| `rfcs/accepted/` | `Accepted` | The architect or the owner has accepted the design. Now it is built |
| `rfcs/done/` | `Implemented`, or `Implemented-with-Errata` | It was released. From now on it is a record |
| `rfcs/archive/` | `Withdrawn`, or `Superseded` | It will not be built, or another RFC took its place. The file says why |

- **No RFC is ever deleted,** and no number is used twice.
- A large one has a work order in `rfcs/handoffs/`. It says how to build the thing, and cannot change what was decided. When the work shows that the decision was wrong, the RFC is changed first: it gets an *amendment* with a date.
- At a release, `cargo xtask rfc promote` moves what was built to `done/`, and enters it in the index.

## Writing one

1. Make the file `rfcs/proposed/RFC-<release>-<number>-<title-in-words>.md`. The numbers start with 001 in each release.
2. Begin with these lines:

   ```text
   # RFC-0.58-001: A sentence that says what will be true

   **Status:** Proposed
   **Milestone:** 0.58
   **Ships in:** 0.58
   **Tracks:** E-210
   ```

   `Ships in` holds the release and nothing else, because a command reads it. `Tracks` names the problem that it solves.
3. Say **what is wrong**, **what is required**, and **what you decided and why**. Name the ways that you did not take. End with **acceptance criteria**: sentences that will be true when the work is done, and that somebody else can check.
4. Enter it in the [index](https://github.com/nabbisen/fjell-os/blob/main/rfcs/README.md), and run `cargo xtask consistency-check --all`.
5. When it is built, add a line `**Evidence:**` that shows it: `file:<path>`, `test:<path>::<name>`, `syscall:<name>`, or a line of a [kept log](./tests-and-checks.md). A check looks whether each of them exists.

## When an RFC says more than was built

> **An RFC may not be marked Implemented if its normative text makes a claim the merged code does not satisfy.**

Then it is `Implemented-with-Errata`, and the [errata register](https://github.com/nabbisen/fjell-os/blob/main/rfcs/ERRATA.md) says what is missing. This also holds when somebody notices it years later. The mark stays, even after a repair. **No release is made while an erratum is open.**

The whole policy is in [RFC 000](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/000-rfc-lifecycle-policy.md). If this page differs from it, RFC 000 is right.
