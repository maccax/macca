---
name: GetScriptRecordPointCount
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetScriptRecordPointCount

Returns the number of points in the record, or zero if it is missing.

```lua
GetScriptRecordPointCount(recordId: uint32): integer
```

## Parameters

- `recordId` (uint32): Record ID.

## Returns

Returns the number of points in the record, or zero if it is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRecordPointCount(0))
```
