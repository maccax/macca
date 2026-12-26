---
name: TryGetRecordString
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# TryGetRecordString

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tries to read a text field into a 16-byte managed string descriptor.

```lua
TryGetRecordString(recordId: uint32, fieldKey: uint32, stringOutput: output pointer, selector: uint32): boolean
```

## Parameters

- `recordId` (uint32): Unsigned 32-bit value. Its domain is not confirmed yet.
- `fieldKey` (uint32): Unsigned 32-bit value. Its domain is not confirmed yet.
- `stringOutput` (output pointer): Writable caller-owned storage. Its layout must match the operation.
- `selector` (uint32): Unsigned 32-bit value. Its domain is not confirmed yet.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.
