---
name: SetEntityAsMissionEntity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityAsMissionEntity

Gives the caller control of the entity for the mission.

```lua
SetEntityAsMissionEntity(entity: Entity, hostOption: boolean, takeOwnership: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `hostOption` (boolean): Mission ownership option forwarded when an existing claim is reassigned. Its effect on each host type is not confirmed yet. Seen in the game: 1, 0.
- `takeOwnership` (boolean): Allows control to be transferred from a previous owner.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityAsMissionEntity(PlayerPedId(), true, true)
```

See also: DoesThreadOwnThisEntity, IsEntityAMissionEntity, HasAnimEventFired
