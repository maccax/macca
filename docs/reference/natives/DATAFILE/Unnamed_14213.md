---
name: Unnamed_14213
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# Unnamed_14213

Validates a parsed field and copies its 32-bit payload into the output when the typed lookup succeeds.

```lua
Unnamed_14213(recordId: uint32, fieldKey: uint32, wordOutput: output pointer, selector: uint32): boolean
```

## Parameters

- `recordId` (uint32): Unsigned 32-bit value. Its domain is unconfirmed.
- `fieldKey` (uint32): Unsigned 32-bit value. Its domain is unconfirmed.
- `wordOutput` (output pointer): Writable caller-owned storage. Its layout must match the operation.
- `selector` (uint32): Unsigned 32-bit value. Its domain is unconfirmed.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14213` is a placeholder. An idea? Open an issue.
