---
name: GetPlayerInteractionTargetEntity
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerInteractionTargetEntity

Finds the player's interaction target and writes its entity reference to the output.

```lua
GetPlayerInteractionTargetEntity(player: uint32, targetOptionA: boolean = false, targetOptionB: boolean = false): (boolean, Entity)
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `targetOptionA` (boolean): Additional target a switch. The effect of each state is unresolved.
- `targetOptionB` (boolean): Additional target b switch. The effect of each state is unresolved.

## Returns

- `found` (boolean): True if the lookup succeeds. Read the separate output only for a successful lookup.
- `outEntity` (Entity): Entity selected by the query.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, outEntity = GetPlayerInteractionTargetEntity(0)
print(found, outEntity)
```

See also: GetEntityPlayerIsFreeAimingAt, IsPlayerFreeAimingAtEntity, GetPlayerFreeAimClosestEntity, GetPlayerTargetEntity, IsPlayerFreeAiming
