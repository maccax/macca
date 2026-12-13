---
name: IsPlayerFreeAimingAtEntity
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsPlayerFreeAimingAtEntity

Checks whether the player is free aiming at the specified entity.

```lua
IsPlayerFreeAimingAtEntity(player: uint32, entity: Entity): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `entity` (Entity): World entity used as the target or attachment reference.

## Returns

true if the player is free aiming at the specified entity, otherwise false.

## Notes

Client only.

See also: GetPlayerInteractionTargetEntity, GetEntityPlayerIsFreeAimingAt, GetPlayerFreeAimClosestEntity, GetPlayerTargetEntity, IsPlayerFreeAiming
