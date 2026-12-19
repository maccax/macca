---
name: SetScriptRecordIntField
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetScriptRecordIntField

Writes a 32-bit value to a type-2 field of a script record. The field must match the record schema.

```lua
SetScriptRecordIntField(recordId: uint32, fieldIndex: uint32, value: integer): void
```

## Parameters

- `recordId` (uint32): Identifier used to select the record. Unsigned integer input. Its valid application range is unresolved.
- `fieldIndex` (uint32): Index of a type 2 field in the record schema.
- `value` (integer): Integer to store in the selected field.

## Returns

No return value.
