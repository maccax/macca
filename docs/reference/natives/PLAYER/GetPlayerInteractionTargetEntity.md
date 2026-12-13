---
name: GetPlayerInteractionTargetEntity
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# GetPlayerInteractionTargetEntity

Finds the player’s interaction target and writes its entity reference to the output.

```lua
GetPlayerInteractionTargetEntity(player: uint32, outEntity: out<Entity>, targetOptionA: boolean, targetOptionB: boolean): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `outEntity` (out<Entity>): Writable storage for the resulting entity reference.
- `targetOptionA` (boolean): Additional target a switch. The effect of each state is unresolved. Observed values include false.
- `targetOptionB` (boolean): Additional target b switch. The effect of each state is unresolved. Observed values include false.

## Returns

true if the lookup succeeds. Read the separate output only for a successful lookup.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by GetPlayerInteractionTargetEntity.
```

See also: GetEntityPlayerIsFreeAimingAt, IsPlayerFreeAimingAtEntity, GetPlayerFreeAimClosestEntity, GetPlayerTargetEntity, IsPlayerFreeAiming
