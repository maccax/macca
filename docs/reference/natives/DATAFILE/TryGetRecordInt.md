---
name: TryGetRecordInt
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# TryGetRecordInt

Reads an integer field, or converts a supported floating-point field to a signed integer, into the caller's output word.

```lua
TryGetRecordInt(recordId: uint32, fieldKey: uint32, integerOutput: output pointer, selector: uint32): boolean
```

## Parameters

- `recordId` (uint32): Unsigned 32-bit value. Its domain is unconfirmed.
- `fieldKey` (uint32): Unsigned 32-bit value. Its domain is unconfirmed.
- `integerOutput` (output pointer): Writable caller-owned storage. Its layout must match the operation.
- `selector` (uint32): Unsigned 32-bit value. Its domain is unconfirmed.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.
