---
name: ResetScriptRecordStateAndValue
kind: native
category: UNKNOWN
status: experimental
confidence: verified
---

# ResetScriptRecordStateAndValue

Resets the state and value of a marked record. Repeated calls have no effect until it is marked again.

```lua
ResetScriptRecordStateAndValue(recordId: integer): void
```

## Parameters

- `recordId` (integer): Record ID.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: record ID
ResetScriptRecordStateAndValue(recordId)
```
