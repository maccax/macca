---
name: IsPlayerFreeAiming
kind: native
category: PLAYER
status: experimental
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

Client only.

See also: GetPlayerInteractionTargetEntity, GetEntityPlayerIsFreeAimingAt, IsPlayerFreeAimingAtEntity, GetPlayerFreeAimClosestEntity, GetPlayerTargetEntity
