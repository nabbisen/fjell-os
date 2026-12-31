# Standards Mapping

**Read against the tree at:** 0.57

What Fjell has today, next to what two sets of security requirements ask for: Annex I of the EU Cyber Resilience Act (CRA), and IEC 62443. It is for somebody who considers Fjell as a part of a product.

**Fjell does not claim to be compliant with, certified for, or conformant with any of them.** Only a conformity assessment body can say that. The CRA binds manufacturers that place a product on the EU market, and Fjell is not on it
(RFC-0.27-003).

## How to read the status

- **`met`** — the thing exists, and the evidence shows it.
- **`partial`** — a part exists. The row says what is missing.
- **`not-met`** — it does not exist, or nothing can be shown for it.
- **`roadmap`** — it is planned, or it is written down and was never used.
- **`not-applicable`** — the clause is about something that Fjell does not have. The row says when to look again.
- **`unassessed`** — nobody on the project has read the text of the requirement, so there is no verdict. This is every row about IEC 62443.

**`consistency-check standards-mapping` holds that each status is one of these, and that each piece of evidence exists. It cannot tell whether the evidence supports the row.** The architect reads each row again before every release. A `not-met` row does not
stop a release. Evidence that has disappeared does.

## CRA Annex I, Part I: what the product must be

The text is quoted from Regulation (EU) 2024/2847 of 23 October 2024 (OJ L, 20.11.2024, pages 67 and 68 of the official PDF, read on 2026-08-31).

> (1) Products with digital elements shall be designed, developed and
> produced in such a way that they ensure an appropriate level of
> cybersecurity based on the risks.
>
> (2) On the basis of the cybersecurity risk assessment referred to in
> Article 13(2) and where applicable, products with digital elements shall:
>
> (a) be made available on the market without known exploitable
> vulnerabilities;
>
> (b) be made available on the market with a secure by default
> configuration, unless otherwise agreed between manufacturer and business
> user in relation to a tailor-made product with digital elements,
> including the possibility to reset the product to its original state;
>
> (c) ensure that vulnerabilities can be addressed through security
> updates, including, where applicable, through automatic security updates
> that are installed within an appropriate timeframe enabled as a default
> setting, with a clear and easy-to-use opt-out mechanism, through the
> notification of available updates to users, and the option to
> temporarily postpone them;
>
> (d) ensure protection from unauthorised access by appropriate control
> mechanisms, including but not limited to authentication, identity or
> access management systems, and report on possible unauthorised access;
>
> (e) protect the confidentiality of stored, transmitted or otherwise
> processed data, personal or other, such as by encrypting relevant data at
> rest or in transit by state of the art mechanisms, and by using other
> technical means;
>
> (f) protect the integrity of stored, transmitted or otherwise processed
> data, personal or other, commands, programs and configuration against any
> manipulation or modification not authorised by the user, and report on
> corruptions;
>
> (g) process only data, personal or other, that are adequate, relevant and
> limited to what is necessary in relation to the intended purpose of the
> product with digital elements (data minimisation);
>
> (h) protect the availability of essential and basic functions, also after
> an incident, including through resilience and mitigation measures against
> denial-of-service attacks;
>
> (i) minimise the negative impact by the products themselves or connected
> devices on the availability of services provided by other devices or
> networks;
>
> (j) be designed, developed and produced to limit attack surfaces,
> including external interfaces;
>
> (k) be designed, developed and produced to reduce the impact of an
> incident using appropriate exploitation mitigation mechanisms and
> techniques;
>
> (l) provide security related information by recording and monitoring
> relevant internal activity, including the access to or modification of
> data, services or functions, with an opt-out mechanism for the user;
>
> (m) provide the possibility for users to securely and easily remove on a
> permanent basis all data and settings and, where such data can be
> transferred to other products or systems, ensure that this is done in a
> secure manner.

| ID | Requirement | Status | What Fjell has | Evidence |
|----|-------------|--------|-----------|----------|
| CRA-I-1 | (1) Cybersecurity that fits the risks | partial | A threat model with 26 in-scope threats. Each names its defence, what of it holds today, and what remains. **Missing:** three threats have no working defence (T23, T24, T25), and several defences are designed and not built | [Threat model](../security/threat-model-v1.md) |
| CRA-I-2a | (2)(a) No known exploitable vulnerabilities when placed on the market | not-applicable | Fjell was never placed on the market. Look again at the first release that is meant for it | — |
| CRA-I-2b | (2)(b) Secure by default, and a way back to the original state | partial | Authority is refused unless a rule allows it. **Missing:** every image contains test programs and test input (row 62), a node trusts no key (row 6), and there is no way to set a node back | [Capability & Lease](../external-design/capability-lease.md); [Known Limitations](../releasing/v1-limitations.md) |
| CRA-I-2c | (2)(c) Security updates, automatic, with a way to refuse or postpone | not-met | **A node cannot be updated** (row 42). Bundles can be signed and checked on the host, and a rule against older versions exists | [Known Limitations](../releasing/v1-limitations.md); [RFC-v0.9-004](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/RFC-v0.9-004-bundle-builder-and-signed-service-package.md); [RFC-v0.11-003](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/RFC-v0.11-003-bundle-signing-pipeline-and-key-material-management.md) |
| CRA-I-2d | (2)(d) Protection from unauthorised access, and a report of attempts | partial | A task reaches a resource only through a capability. The kernel checks its kind, rights, scope and lease on every use. **Missing:** two calls need no capability (row 54), some images hold more than they use (row 58), and **most refusals leave no record** (row 11) | [Capability & Lease](../external-design/capability-lease.md); [Threat model](../security/threat-model-v1.md) (T1, T2, T17); [Known Limitations](../releasing/v1-limitations.md) |
| CRA-I-2e | (2)(e) Confidentiality of data, stored and sent | partial | Signing keys are encrypted where they are stored, on the host. **Missing:** the store on a node is not encrypted. The cryptography for a channel to the outside is development code that no service uses (row 49) | [RFC-v0.16-006](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/RFC-v0.16-006-key-handling-encryption-patch.md); [fjell-sxt-crypto](https://github.com/nabbisen/fjell-os/blob/main/crates/fjell-sxt-crypto/src/lib.rs); [Known Limitations](../releasing/v1-limitations.md) |
| CRA-I-2f | (2)(f) Integrity of data, commands, programs and configuration, and a report of damage | partial | The kernel says who sent a message, and nobody can forge it. A node checks its store when it starts, and prints what it found. **Missing:** no node checks a signature (T9), a checksum finds damage and not tampering (row 50), and no audit record reports damage | [Threat model](../security/threat-model-v1.md) (T9, T15, T17, T21); [Known Limitations](../releasing/v1-limitations.md) |
| CRA-I-2g | (2)(g) Only the data that is needed | not-applicable | Fjell collects no data of its own. Look again for each service that handles personal data | — |
| CRA-I-2h | (2)(h) Availability of essential functions, and resistance to denial of service | not-met | **One service that never yields stops the whole node** (T24, row 52), and nothing starts a failed service again (row 56). What exists is smaller: a presentation that is missing or has crashed does not stop the others (T22), and many tables in the kernel have a limit for each owner | [Threat model](../security/threat-model-v1.md) (T22, T24); [Known Limitations](../releasing/v1-limitations.md) |
| CRA-I-2i | (2)(i) Little harm to other devices and networks | not-applicable | No node can reach a network (row 25). Look again when one can | [Known Limitations](../releasing/v1-limitations.md) |
| CRA-I-2j | (2)(j) A small attack surface | partial | The system calls that exist are the ones that are declared and published, and a check holds all three equal. A node has no network and no command line. **Missing:** a test program with wide authority, and test input on the serial console, are in every image (row 62) | [syscall_surface.rs](https://github.com/nabbisen/fjell-os/blob/main/tools/fjell-consistency-check/src/syscall_surface.rs); [syscall_doc.rs](https://github.com/nabbisen/fjell-os/blob/main/tools/fjell-consistency-check/src/syscall_doc.rs); [Known Limitations](../releasing/v1-limitations.md) |
| CRA-I-2k | (2)(k) Techniques that limit what an incident can do | partial | Services run in user mode, each in an address space of its own, with the capabilities that it was given. The code is Rust. Every `unsafe` site carries a reason. **Missing:** a driver can reach all memory through its device (row 53), and no other technique, such as random addresses or stack protection, was built or examined | [release_rehearsal.rs](https://github.com/nabbisen/fjell-os/blob/main/crates/fjell-tools/src/release_rehearsal.rs) (gates 2 and 3); [Threat model](../security/threat-model-v1.md) (T4, T5, T6) |
| CRA-I-2l | (2)(l) Recording what happens inside, with a way to switch it off | partial | The kernel records events that matter for security, and `auditd` prints them. **Missing:** the records are lost at a power cycle and go to no other machine (row 37), some uses of authority leave none (rows 11, 45), and some records say what did not happen (row 45). There is no switch, because there is no end user | [ring.rs](https://github.com/nabbisen/fjell-os/blob/main/crates/fjell-kernel/src/audit/ring.rs); [Threat model](../security/threat-model-v1.md) (T16); [Known Limitations](../releasing/v1-limitations.md) |
| CRA-I-2m | (2)(m) Safe and easy removal of all data and settings | not-met | There is no command to erase a node. That a key is erased from the host's memory was never checked (row 5) | [Known Limitations](../releasing/v1-limitations.md); [Non-goals](../releasing/v1-non-goals.md) (N23) |

## CRA Annex I, Part II: how vulnerabilities are handled

> Manufacturers of products with digital elements shall:
>
> (1) identify and document vulnerabilities and components contained in
> products with digital elements, including by drawing up a software bill
> of materials in a commonly used and machine-readable format covering at
> the very least the top-level dependencies of the products;
>
> (2) in relation to the risks posed to products with digital elements,
> address and remediate vulnerabilities without delay, including by
> providing security updates; where technically feasible, new security
> updates shall be provided separately from functionality updates;
>
> (3) apply effective and regular tests and reviews of the security of the
> product with digital elements;
>
> (4) once a security update has been made available, share and publicly
> disclose information about fixed vulnerabilities, including a
> description of the vulnerabilities, information allowing users to
> identify the product with digital elements affected, the impacts of the
> vulnerabilities, their severity and clear and accessible information
> helping users to remediate the vulnerabilities; in duly justified cases,
> where manufacturers consider the security risks of publication to
> outweigh the security benefits, they may delay making public information
> regarding a fixed vulnerability until after users have been given the
> possibility to apply the relevant patch;
>
> (5) put in place and enforce a policy on coordinated vulnerability
> disclosure;
>
> (6) take measures to facilitate the sharing of information about
> potential vulnerabilities in their product with digital elements as well
> as in third-party components contained in that product, including by
> providing a contact address for the reporting of the vulnerabilities
> discovered in the product with digital elements;
>
> (7) provide for mechanisms to securely distribute updates for products
> with digital elements to ensure that vulnerabilities are fixed or
> mitigated in a timely manner and, where applicable for security updates,
> in an automatic manner;
>
> (8) ensure that, where security updates are available to address
> identified security issues, they are disseminated without delay and,
> unless otherwise agreed between a manufacturer and a business user in
> relation to a tailor-made product with digital elements, free of charge,
> accompanied by advisory messages providing users with the relevant
> information, including on potential action to be taken.

| ID | Requirement | Status | What Fjell has | Evidence |
|----|-------------|--------|-----------|----------|
| CRA-II-1 | (1) Know the components and their vulnerabilities, with an SBOM | not-met | **There is no SBOM.** Every `Cargo.lock` is compared with the RustSec database on each push and each week. That finds vulnerabilities, and lists no components. The two published crates and the kernel use no third-party code | [Advisory process](../security/advisory-process.md) (section 7) |
| CRA-II-2 | (2) Repair without delay, and security updates apart from others | roadmap | The process names a time for each step. They are aims and not promises, because the project has one maintainer. **No vulnerability was ever reported, and a node cannot be updated** (rows 42, 63) | [Advisory process](../security/advisory-process.md); [SECURITY.md](https://github.com/nabbisen/fjell-os/blob/main/.github/SECURITY.md); [Known Limitations](../releasing/v1-limitations.md) |
| CRA-II-3 | (3) Effective and regular tests and reviews of security | partial | Refusals are tested in the emulator, the unsafe code is audited, and some properties are proved: on every push and before every release. **Missing:** one review looked at the design as an attacker would, in version 0.16, and none has since | [release_rehearsal.rs](https://github.com/nabbisen/fjell-os/blob/main/crates/fjell-tools/src/release_rehearsal.rs); [adversarial-review-v0.16.md](../security/adversarial-review-v0.16.md); [Errata register](https://github.com/nabbisen/fjell-os/blob/main/rfcs/ERRATA.md) |
| CRA-II-4 | (4) Publish what was repaired | roadmap | The process and a register for it exist, and a check holds its form. Nothing was ever published in it | [Advisory process](../security/advisory-process.md); [Advisories](../security/advisories/) |
| CRA-II-5 | (5) A policy for coordinated disclosure | met | One private channel, an answer in 7 days, a decision on severity in 14, and a time after which the reporter may publish. A check holds that both pages say the same | [SECURITY.md](https://github.com/nabbisen/fjell-os/blob/main/.github/SECURITY.md); [Advisory process](../security/advisory-process.md) |
| CRA-II-6 | (6) An address for reports | met | A private advisory on GitHub is the single point of contact | [SECURITY.md](https://github.com/nabbisen/fjell-os/blob/main/.github/SECURITY.md); [Advisory process](../security/advisory-process.md) (section 1) |
| CRA-II-7 | (7) A secure way to distribute updates | not-met | **There is none,** and no node could apply an update (row 42) | [Known Limitations](../releasing/v1-limitations.md); [RFC-v0.9-004](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/RFC-v0.9-004-bundle-builder-and-signed-service-package.md) |
| CRA-II-8 | (8) Security updates without delay and free of charge, with advice | roadmap | The form of the advice is decided. Nothing was ever sent out, and nobody has decided that it is free of charge | [Advisory process](../security/advisory-process.md) (section 5) |

## IEC 62443

**There is no verdict in this part.** The standards are sold, and the project has not bought them. So the tables use only what is public, the names of the practices and of the foundational requirements, and list what Fjell has on the same subject. Whether
that is what the standard asks for is not known.

### IEC 62443-4-1: how a product is developed

| ID | Practice | Status | What Fjell has on this subject | Evidence |
|----|------------------------------------------------|--------|-----------|----------|
| IEC-4-1-SM | Security Management | unassessed | Changes are decided in RFCs. Every defect that is found is recorded | [RFC 000](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/000-rfc-lifecycle-policy.md); [Errata register](https://github.com/nabbisen/fjell-os/blob/main/rfcs/ERRATA.md) |
| IEC-4-1-SR | Specification of Security Requirements | unassessed | The requirements and their status, the threat model, the non-goals | [Requirements](../requirements/requirements-definition.md); [Threat model](../security/threat-model-v1.md); [Non-goals](../releasing/v1-non-goals.md) |
| IEC-4-1-SD | Secure by Design | unassessed | Eight invariants, and the design rules | [Direction](../identity/v1-direction.md); [Design rules](../design-rules/) |
| IEC-4-1-SI | Secure Implementation | unassessed | Rust, and a reason at every `unsafe` site and every access to a device, which the build checks | [Unsafe code](../assurance/unsafe-charter.md); [release_rehearsal.rs](https://github.com/nabbisen/fjell-os/blob/main/crates/fjell-tools/src/release_rehearsal.rs) (gates 2 and 3) |
| IEC-4-1-SVV | Security Verification and Validation Testing | unassessed | Tests of refusals in the emulator, property tests, fuzzing, proofs | [test_all.rs](https://github.com/nabbisen/fjell-os/blob/main/crates/fjell-tools/src/test_all.rs); [release_rehearsal.rs](https://github.com/nabbisen/fjell-os/blob/main/crates/fjell-tools/src/release_rehearsal.rs) |
| IEC-4-1-DM | Management of security-related issues | unassessed | The errata register, and a separate process for reports from outside | [Errata register](https://github.com/nabbisen/fjell-os/blob/main/rfcs/ERRATA.md); [SECURITY.md](https://github.com/nabbisen/fjell-os/blob/main/.github/SECURITY.md) |
| IEC-4-1-SUM | Security Update Management | unassessed | Signing on the host. No node can be updated (row 42) | [RFC-v0.9-004](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/RFC-v0.9-004-bundle-builder-and-signed-service-package.md); [Known Limitations](../releasing/v1-limitations.md) |
| IEC-4-1-SG | Security Guidelines | unassessed | What an operator has to do, and the known limitations | [Threat model](../security/threat-model-v1.md); [Known Limitations](../releasing/v1-limitations.md) |

### IEC 62443-4-2: what a component does

| ID | Foundational requirement | Status | What Fjell has on this subject | Evidence |
|----|------------------------------------------------------------------|--------|-----------|----------|
| IEC-4-2-FR1 | FR1 — Identification and Authentication Control | unassessed | The kernel names the sender of every message. There are no users to identify | [Threat model](../security/threat-model-v1.md) (T17) |
| IEC-4-2-FR2 | FR2 — Use Control | unassessed | Capabilities with rights, checked on every use. A broker with rules, and refusal as its default | [Capability & Lease](../external-design/capability-lease.md); [Threat model](../security/threat-model-v1.md) (T1, T2) |
| IEC-4-2-FR3 | FR3 — System Integrity | unassessed | Checksums on the store. No signature is checked on a node | [Threat model](../security/threat-model-v1.md) (T7, T9, T15) |
| IEC-4-2-FR4 | FR4 — Data Confidentiality | unassessed | Encrypted signing keys on the host. No encryption on a node | [RFC-v0.16-006](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/RFC-v0.16-006-key-handling-encryption-patch.md); [fjell-sxt-crypto](https://github.com/nabbisen/fjell-os/blob/main/crates/fjell-sxt-crypto/src/lib.rs) |
| IEC-4-2-FR5 | FR5 — Restricted Data Flow | unassessed | A task sends a message only through a capability. No network | [Capability & Lease](../external-design/capability-lease.md); [Non-goals](../releasing/v1-non-goals.md) (N2) |
| IEC-4-2-FR6 | FR6 — Timely Response to Events | unassessed | An audit trail on the console of the machine | [ring.rs](https://github.com/nabbisen/fjell-os/blob/main/crates/fjell-kernel/src/audit/ring.rs); [Threat model](../security/threat-model-v1.md) (T16) |
| IEC-4-2-FR7 | FR7 — Resource Availability | unassessed | Limits for each owner in some tables. One service can stop the node | [Threat model](../security/threat-model-v1.md) (T24); [Known Limitations](../releasing/v1-limitations.md) |
