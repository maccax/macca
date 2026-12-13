---
name: Unnamed_14174
kind: native
category: TASK
status: experimental
confidence: probable
---

# Unnamed_14174

Tries to resolve a scenario point and writes a 16-byte record. The output is initially cleared.

```lua
Unnamed_14174(pointRef: bytes[16], result: output pointer): boolean
```

## Parameters

- `pointRef` (bytes[16]): Packed record. The field layout is unconfirmed.
- `result` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14174` is a placeholder. An idea? Open an issue.
