---
name: WriteScriptRecordBlock16
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# WriteScriptRecordBlock16

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Copies 16 bytes into a type-9 field of an existing script record.

```lua
WriteScriptRecordBlock16(recordId: uint32, fieldIndex: uint32, data: bytes[16]): void
```

## Parameters

- `recordId` (uint32): Identifier used to select the record. Unsigned integer input. Which values are valid is not known yet.
- `fieldIndex` (uint32): Selector of the field in the record. Unsigned integer input. Which values are valid is not known yet. Seen in the game: 0.
- `data` (bytes[16]): Inline 16-byte record. How it is laid out inside is not known yet.

## Returns

No return value.
