---
name: GetScriptRecordState
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetScriptRecordState

Reads the record state, or zero if missing.

```lua
GetScriptRecordState(recordId: integer): uint32
```

## Parameters

- `recordId` (integer): Record ID.

## Returns

Reads the record state, or zero if missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: record ID
print(GetScriptRecordState(recordId))
```
