---
name: SetScriptRecordValue
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# SetScriptRecordValue

Sets the integer value of an existing record.

```lua
SetScriptRecordValue(recordId: integer, value: integer): void
```

## Parameters

- `recordId` (integer): Record ID.
- `value` (integer): New integer value for the record.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: record ID
-- value: new integer value for the record
SetScriptRecordValue(recordId, value)
```
