---
name: IsPlayerFreeAimingAtEntity
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerFreeAimingAtEntity(PlayerId(), PlayerPedId()))
```

See also: GetPlayerInteractionTargetEntity, GetEntityPlayerIsFreeAimingAt, GetPlayerFreeAimClosestEntity, GetPlayerTargetEntity, IsPlayerFreeAiming
