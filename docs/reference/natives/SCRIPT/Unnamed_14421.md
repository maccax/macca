---
name: Unnamed_14421
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_14421

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates a registry under a condition and returns the processing status. The input structure is not known yet.

```lua
Unnamed_14421(record: bytes[32], code: integer): boolean
```

## Parameters

- `record` (bytes[32]): Thirty-two-byte block, the first word contributes to the key and the second half supplies data.
- `code` (integer): High half of the combined key.

## Returns

Boolean. Updates a registry under a condition and returns the processing status.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_14421` is a placeholder. An idea? Open an issue.
