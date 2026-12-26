---
name: SetScriptRecordIntField
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetScriptRecordIntField

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Writes a 32-bit value to a type-2 field of a script record. The field must match the record schema.

```lua
SetScriptRecordIntField(recordId: uint32, fieldIndex: uint32, value: integer): void
```

## Parameters

- `recordId` (uint32): Identifier used to select the record. Unsigned integer input. Which values are valid is not known yet.
- `fieldIndex` (uint32): Index of a type 2 field in the record schema.
- `value` (integer): Integer to store in the selected field.

## Returns

No return value.
