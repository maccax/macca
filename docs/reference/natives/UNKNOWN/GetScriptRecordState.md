---
name: GetScriptRecordState
kind: native
category: UNKNOWN
status: stable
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

The script record's state, or 0 if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRecordState(0))
```
