# Trust Report

**Read against the tree at:** 0.57

The report that every release ships: what the system may do, and on what evidence. [RFC 061](https://github.com/nabbisen/fjell-os/blob/main/rfcs/done/061-v1-direction-and-identity.md) §6 fixes what it must hold.
The one of the newest release is [`releases/trust-report.txt`](https://github.com/nabbisen/fjell-os/blob/main/releases/trust-report.txt).

```bash
cargo xtask trust-report --dry-run    # print it, and write nothing
cargo xtask trust-report --verify     # check the committed one against the test run that it names
```

**Without `--dry-run` the command writes `releases/trust-report.txt`**, which is a record of a release. Do that only at a release.

It describes the source tree in which it runs. It says nothing about a running node.

| § | It must hold | It holds today |
|---|---|---|
| 1. Capabilities | For each service: the kinds that it asks for, the kinds that it gets, and any gap | The manifests that are in the repository. **There is one, of an example. No service of the system image is in it** |
| 2. Leases | For each service: its leases, their epochs, and how each is revoked | **How often the words `LeaseId` and `LeaseEpoch` occur in the source** |
| 3. Measurement chain | The SHA-256 of every service image, the data against rollback, the digest of the bundle | **The name and the size of every image** |
| 4. Semantic catalog | Its version, who owns each range of tags, the digest of its schema | The version, the number of entries, the digest, and whether the committed schema is what the code generates |
| 5. Unsafe code | The number of sites, by category | The number of sites, how many have a comment, and the verdict of the check |
| 6. Test evidence | How many tests ran, and whether the checks passed | The newest full run, each tier of it, and a count of the host tests |

**Sections 1 to 3 are the ones that would explain the authority of a running system, and they do not** (row 61 of [Known Limitations](../releasing/v1-limitations.md#row-61)). The grants of every service are in
`crates/fjell-kernel/src/task/spawn.rs`, and [User-Space Services](../external-design/services.md) lists the services.
