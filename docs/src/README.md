<p align="center">
  <img src="./images/logo.png" alt="Fjell OS" width="160">
</p>

# Fjell OS Documentation

**Read against the tree at:** 0.57

Fjell OS is a small operating system in Rust, for RISC-V. Its kernel does little: it keeps programs apart, carries their messages, and checks that each has the authority for what it asks. Everything
else runs as an ordinary program outside the kernel.

It is at version 0, and **it runs in the QEMU emulator only**. [Known Limitations](./releasing/v1-limitations.md) says what does not work yet.

## Where to go

| You want to | Read |
|---|---|
| **Find out whether it is for you** | [What is Fjell OS?](./intro/what-is-fjell.md), then [Why Fjell OS?](./intro/why-fjell.md) |
| **Run it** | [Quick Start](./tutorials/quick-start.md) |
| **Write a service** | [SDK Overview](./sdk/overview.md), then [Writing a Service](./sdk/writing-a-service.md) |
| **Look up a call** | [System Calls](./api/syscalls.md) |
| **Understand how it works** | [Architecture Overview](./architecture/overview.md), then [External Design](./external-design/) |
| **Know what it promises, and what holds today** | [Requirements](./requirements/requirements-definition.md) and [how far they are met](./requirements/requirements-status.md) |
| **Change it** | [Local Development](./internals/local-development.md), then the [RFC Process](./contributing/rfc-process.md) |
| **Judge its security** | [Threat Model](./security/threat-model-v1.md) |
| **Report a vulnerability** | [Reporting a Vulnerability](./security/advisory-process.md) |

## Four kinds of page

| Kind | It says | It changes |
|---|---|---|
| **What must be true** | The requirements, the design rules, the published interfaces. Marked **Normative** at the top | Only when somebody decides so. Never to match the code |
| **How it works today** | Everything else in the sections above *Records*. It names the version it was last compared with the code | Together with the code |
| **Why it is so** | The [Architecture Decisions](./adr/) | A decision is replaced, not edited |
| **What happened** | The [Records](./history/). Marked **Historical** at the top | Never |

**When a page and the code disagree, one of them is wrong, and it is not always the page.** [How This Documentation Is Kept](./assurance/documentation-audit.md) says what to do then.

The forward plan is not in this book. It is [`ROADMAP.md`](https://github.com/nabbisen/fjell-os/blob/main/ROADMAP.md) in the repository.
