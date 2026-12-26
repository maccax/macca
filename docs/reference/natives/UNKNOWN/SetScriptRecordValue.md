---
name: SetScriptRecordValue
kind: native
category: UNKNOWN
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptRecordValue(0, 0)
```
