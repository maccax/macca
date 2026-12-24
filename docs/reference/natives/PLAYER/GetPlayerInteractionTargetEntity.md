---
name: GetPlayerInteractionTargetEntity
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerInteractionTargetEntity

Returns what the player can interact with right now.

```lua
GetPlayerInteractionTargetEntity(player: uint32, targetOptionA: boolean = false, targetOptionB: boolean = false): (boolean, Entity)
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `targetOptionA` (boolean): Additional target a switch. The effect of each state is unresolved.
- `targetOptionB` (boolean): Additional target b switch. The effect of each state is unresolved.

## Returns

- `found` (boolean): True when the game found it.
- `target` (Entity): The entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, target = GetPlayerInteractionTargetEntity(0)
print(found, target)
```

See also: GetEntityPlayerIsFreeAimingAt, IsPlayerFreeAimingAtEntity, GetPlayerFreeAimClosestEntity, GetPlayerTargetEntity, IsPlayerFreeAiming
