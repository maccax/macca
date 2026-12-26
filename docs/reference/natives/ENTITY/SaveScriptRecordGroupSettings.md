---
name: SaveScriptRecordGroupSettings
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SaveScriptRecordGroupSettings

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a settings group for this key pair and returns true if it was added. Leaves an existing group unchanged.

```lua
SaveScriptRecordGroupSettings(recordId: uint32, groupId: integer): boolean
```

## Parameters

- `recordId` (uint32): Record ID.
- `groupId` (integer): Second key identifying the settings group for this record.

## Returns

Creates a settings group for this key pair and returns true if it was added. Leaves an existing group unchanged.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SaveScriptRecordGroupSettings(recordId, groupId)
```
