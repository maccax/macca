---
name: WriteScriptRecordInt32
kind: native
category: MISC
status: experimental
confidence: strong
---

# WriteScriptRecordInt32

Writes a number into a field of a script record.

```lua
WriteScriptRecordInt32(recordId: uint32, fieldIndex: uint32, value: integer): void
```

## Parameters

- `recordId` (uint32): The record, given by CreateScriptRecord.
- `fieldIndex` (uint32): The field of the record.
- `value` (integer): The value to write.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: given by CreateScriptRecord
-- fieldIndex: the field of the record
WriteScriptRecordInt32(recordId, fieldIndex, 1)
```

See also: CreateScriptRecord
