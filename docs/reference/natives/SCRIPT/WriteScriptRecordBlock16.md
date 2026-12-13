---
name: WriteScriptRecordBlock16
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# WriteScriptRecordBlock16

Copies 16 bytes into a type-9 field of an existing script record.

```lua
WriteScriptRecordBlock16(recordId: uint32, fieldIndex: uint32, data: bytes[16]): void
```

## Parameters

- `recordId` (uint32): Identifier used to select the record. Unsigned integer input. Its valid application range is unresolved.
- `fieldIndex` (uint32): Selector of the field in the record. Unsigned integer input. Its valid application range is unresolved. Observed values (0).
- `data` (bytes[16]): Inline 16-byte record. The internal layout is unresolved.

## Returns

No return value.
