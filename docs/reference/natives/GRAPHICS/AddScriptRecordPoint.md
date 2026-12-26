---
name: AddScriptRecordPoint
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# AddScriptRecordPoint

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Appends a position to the point list of a script record.

```lua
AddScriptRecordPoint(recordId: uint32, position: vector3): void
```

## Parameters

- `recordId` (uint32): Script record ID.
- `position` (vector3): World position.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddScriptRecordPoint(recordId, position)
```
