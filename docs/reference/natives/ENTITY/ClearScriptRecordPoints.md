---
name: ClearScriptRecordPoints
kind: native
category: ENTITY
status: stable
confidence: verified
---

# ClearScriptRecordPoints

Removes all points from the record.

```lua
ClearScriptRecordPoints(recordId: uint32): void
```

## Parameters

- `recordId` (uint32): Record ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearScriptRecordPoints(0)
```
