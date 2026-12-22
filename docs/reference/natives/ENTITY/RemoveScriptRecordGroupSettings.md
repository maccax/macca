---
name: RemoveScriptRecordGroupSettings
kind: native
category: ENTITY
status: stable
confidence: strong
---

# RemoveScriptRecordGroupSettings

Removes the specified group settings and returns true if the key pair existed.

```lua
RemoveScriptRecordGroupSettings(recordId: uint32, groupId: integer): boolean
```

## Parameters

- `recordId` (uint32): Record ID.
- `groupId` (integer): Second key identifying the settings group for this record.

## Returns

Removes the specified group settings and returns true if the key pair existed.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RemoveScriptRecordGroupSettings(0, 0))
```
