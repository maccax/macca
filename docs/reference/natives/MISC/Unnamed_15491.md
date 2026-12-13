---
name: Unnamed_15491
kind: native
category: MISC
status: experimental
confidence: probable
---

# Unnamed_15491

Finds a matching spatial record and writes its 32-bit identifier to the output.

```lua
Unnamed_15491(position: bytes[16], result: output pointer): boolean
```

## Parameters

- `position` (bytes[16]): Packed record. The field layout is unconfirmed.
- `result` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_15491` is a placeholder. An idea? Open an issue.
