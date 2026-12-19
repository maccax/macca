---
name: IsPlayerFreeAiming
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsPlayerFreeAiming

Checks whether the player is free aiming.

```lua
IsPlayerFreeAiming(player: uint32): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

true if the player is free aiming, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerFreeAiming(0))
```

See also: GetPlayerInteractionTargetEntity, GetEntityPlayerIsFreeAimingAt, IsPlayerFreeAimingAtEntity, GetPlayerFreeAimClosestEntity, GetPlayerTargetEntity
