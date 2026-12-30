# RFC Process

**Read against the tree at:** 0.57

See `rfcs/done/000-rfc-lifecycle-policy.md` for the authoritative policy.

Summary (the 5-folder variant that policy adopts):
1. Write the RFC in `rfcs/proposed/`.
2. When it is accepted it moves to `rfcs/accepted/`; the implementer starts only after that sign-off.
3. Implement and test against the acceptance criteria.
4. Move it to `rfcs/done/` and update `Status`. A withdrawn or superseded RFC goes to `rfcs/archive/`.

The `rfc-status-folder` subcheck holds that each RFC's `Status` matches its folder.

*References RFC 000.*
