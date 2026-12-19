---
name: GetPlayerFreeAimClosestEntity
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerFreeAimClosestEntity

Finds the closest free-aim target and writes its reference.

```lua
GetPlayerFreeAimClosestEntity(player: uint32): (boolean, Entity)
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

- `found` (boolean): True if the lookup succeeds. Read the separate output only for a successful lookup.
- `outEntity` (Entity): Entity selected by the query.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, outEntity = GetPlayerFreeAimClosestEntity(0)
print(found, outEntity)
```

See also: GetPlayerInteractionTargetEntity, GetEntityPlayerIsFreeAimingAt, IsPlayerFreeAimingAtEntity, GetPlayerTargetEntity, IsPlayerFreeAiming
