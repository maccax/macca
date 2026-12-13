---
name: GetPlayerFreeAimClosestEntity
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# GetPlayerFreeAimClosestEntity

Finds the closest free-aim target and writes its reference.

```lua
GetPlayerFreeAimClosestEntity(player: uint32, outEntity: out<Entity>): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `outEntity` (out<Entity>): Writable storage for the resulting entity reference.

## Returns

true if the lookup succeeds. Read the separate output only for a successful lookup.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by GetPlayerFreeAimClosestEntity.
```

See also: GetPlayerInteractionTargetEntity, GetEntityPlayerIsFreeAimingAt, IsPlayerFreeAimingAtEntity, GetPlayerTargetEntity, IsPlayerFreeAiming
