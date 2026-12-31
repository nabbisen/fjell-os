# Why Fjell OS?

**Read against the tree at:** 0.57

For people who have to **prove what a device did, and who allowed it**.

On an ordinary system that is hard. A program has the rights of whoever started it, so the rights say little. The logs hold what somebody thought of writing, if they are still there.

## Whom it is for

| You are responsible for | You need to know | What Fjell OS is made to give you |
|---|---|---|
| **An industrial gateway** in a substation, a factory or a water plant, for five to ten years | Who changed what, and who had allowed it | Every right can be followed back to where it came from. Nothing changes unnoticed |
| **Many small nodes in the field,** with little power and a connection that comes and goes | Whether each one still runs what you installed | A node works without a connection, and proves what it runs when it has one |
| **A device under regulation,** in medicine or in safety | Whether an auditor can follow what happened | Records with a type and a meaning, and a build that can be repeated |
| **Any of these, beside a person who does not use a screen** | Whether they can follow it and operate it | The same system and the same records, spoken, in braille or in simple words |

The project weighs every decision against these four. [Direction and Identity](../identity/v1-direction.md#who-it-is-for) describes them exactly.

## What you get today

| | Today |
|---|---|
| A program that was taken over can do only what it holds | **Yes.** But one that controls a disk or a network device [can reach all memory](../releasing/v1-limitations.md#row-53) |
| A right that you take back is dead at once | **Yes,** and that is proved. A window onto a device that is already open [stays open](../releasing/v1-limitations.md#row-12) |
| The same source gives the same system, bit for bit | **Yes,** on the same machine |
| What happened can be read as typed records | **For one start.** They go to the serial console, and [none survives a power cut](../releasing/v1-limitations.md#row-37) |
| A person can follow the node without a screen | **In part.** Text, and braille cells, on a serial console. [What is missing](../releasing/v1-limitations.md#accessibility-and-inclusion--what-does-not-exist-yet) |
| An update is checked, and one that fails is taken back | **No.** [A node cannot be updated](../releasing/v1-limitations.md#row-42) |
| A node can prove from afar what it runs | **No.** It [has no network](../releasing/v1-limitations.md#row-25), and it signs with a development key that everybody knows |

## When it is the wrong choice

- **You need something now.** This is version 0, and no real device runs it.
- **You want to run programs that exist.** There is no POSIX, no container, no browser, no desktop, no package manager and no remote shell. A Fjell node runs services that were written for it.
- **You need a reaction within a guaranteed time.**

Run those on another system beside it. [Non-Goals](../releasing/v1-non-goals.md) says for each why it is left out, and what to use.

**None of this leaves a person out.** A device without a screen is still a device for people, and that is why the fourth row of the first table is there.
