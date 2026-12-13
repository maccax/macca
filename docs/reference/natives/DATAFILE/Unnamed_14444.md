---
name: Unnamed_14444
kind: native
category: DATAFILE
status: experimental
confidence: probable
---

# Unnamed_14444

Validates a parsed record and field, then attempts a typed read into caller-owned storage.

```lua
Unnamed_14444(recordId: uint32, fieldKey: uint32, result: output pointer, selector: uint32): boolean
```

## Parameters

- `recordId` (uint32): Unsigned 32-bit value. Its domain is unconfirmed.
- `fieldKey` (uint32): Unsigned 32-bit value. Its domain is unconfirmed.
- `result` (output pointer): Writable caller-owned storage. Its layout must match the operation.
- `selector` (uint32): Unsigned 32-bit value. Its domain is unconfirmed.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14444` is a placeholder. An idea? Open an issue.
