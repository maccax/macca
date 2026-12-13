---
name: Unnamed_14585
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# Unnamed_14585

Copies data from a keyed vehicle-related record and tests whether its count is nonzero.

```lua
Unnamed_14585(recordKey: uint32, record: output buffer): boolean
```

## Parameters

- `recordKey` (uint32): Key used to look up the record. Unsigned integer input. Its valid application range is unresolved.
- `record` (output buffer): Writable script-owned storage. A matching output binding is required.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14585` is a placeholder. An idea? Open an issue.
