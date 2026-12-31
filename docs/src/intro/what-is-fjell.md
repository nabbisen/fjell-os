# What is Fjell OS?

**Read against the tree at:** 0.57

> **A small, verifiable, memory-safe, and sustainable operating system, for industrial devices, for the edge of the network, and for whatever has to run for a long time.**

An ordinary operating system asks **who you are**. `root` may do everything, and a program may do whatever its user may.

Fjell OS asks **what you hold**. A program can do only what somebody gave it the right to do. The right can be taken back at any moment. And the system can say afterwards who had it.

**It is not finished, and it runs in the QEMU emulator only.** So each idea on this page comes with what is true today.

## The five goals

| Goal | How | Today |
|---|---|---|
| **Fewer holes** that come from errors with memory, or from trust that nobody had stated | All code is Rust. There is no `root`. For each thing that a program may do, it holds a [capability](../external-design/capability-lease.md) | It holds, except for [two calls](../releasing/v1-limitations.md#row-54) that need none |
| **A core that can be proved right.** A large system can only be tested | The kernel does little. The few rules on which everything rests are proved, and not only tested | Three are: a right never grows when it is passed on, a right that was taken back stays dead, and an interrupted write of the boot state leaves a good copy |
| **A failure stays small** | Drivers, storage and audit are ordinary programs outside the kernel. When one fails, the others go on | It holds for a program that crashes. One that never pauses [stops the node](../releasing/v1-limitations.md#row-52), and one that failed is [not started again](../releasing/v1-limitations.md#row-56) |
| **Years without care:** little power, and safe updates | The processor rests when there is nothing to do. An update is written beside the running system, tried, and taken back if it fails | The processor rests, and nothing else saves power. [**There is no update yet**](../releasing/v1-limitations.md#row-42) |
| **Everybody can use it** | A program does not draw. It says what its state means and what can be done. Another program turns that into text, braille, speech or simple words | Text and braille exist, on a serial console. There is no speech, and [nobody can answer a node](../releasing/v1-limitations.md#accessibility-and-inclusion--what-does-not-exist-yet) |

[Requirements](../requirements/requirements-definition.md) says exactly what is asked for, and [Requirements Status](../requirements/requirements-status.md) how far each point is.

## Three streams

In Unix, everything is a file. In Fjell OS, a program speaks in three kinds of message:

| Stream | It says | For example |
|---|---|---|
| **State** | How something is now | *Boot status: ok* |
| **Event** | What happened | *Boot report complete* |
| **Intent** | What a person can do now, and what follows from it | *Restart the node? It will be away for a minute* |

Each message has a type and a meaning, and no layout. So one message serves a person who reads, a person who listens, and a machine. [Semantic Streams & ABDD](../external-design/abdd-semantic.md) shows how it works.

## Three questions that a node must answer

1. **What are you running?**
2. **Who allowed it, and what happened?**
3. **How do I change it, or bring it back, safely?**

**Today it can answer none of them completely.** The [forward plan](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md) is the order in which they become true.

## Where to go next

- [Why Fjell OS?](./why-fjell.md) — whom it is for, and when it is the wrong choice.
- [Quick Start](../tutorials/quick-start.md) — start it on your machine.
- [Architecture Overview](../architecture/overview.md) — how it is built.
