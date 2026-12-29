<p align="center">
  <img src="./images/logo.png" alt="Fjell OS" width="160">
</p>

# Fjell OS Documentation

**Read against the tree at:** 0.57

Welcome to the Fjell OS documentation.

Fjell OS is a memory-safe, capability-based microkernel written in Rust,
targeting RISC-V 64 on QEMU `virt`.  Its design prioritises a verifiable
minimal core, explicit authority boundaries, and an intent-stream interface
that supports ABDD (Accessible by Default and by Design) without hard-coding
any particular presentation modality.

Use the sidebar to navigate. Its sections are:

- **New Users (P1)** — if you are new to Fjell OS: what it is, why, and what it does not set out to be, then the [Quick Start](./tutorials/quick-start.md)
- **Service Authors (P2)** — the SDK, the syscall reference and the ABI pages, for writing a service
- **Reference** — ABI, capability model, IPC, audit, config
- **Design and Architecture** — requirements, the external design, and the architecture pages
- **Internals** — architecture, unsafe policy, local development
- **Architecture Decisions** — rationale behind key design decisions (ADRs)
- **Assurance**, **Audits**, **Security and Compliance**, **Operations and Deployment** and **Releasing** — what is checked, what is claimed and how a release is made
- **Roadmap** and **Development History** — earlier plans, and the records of what was done; the forward plan is `ROADMAP.md` at the root of the repository
