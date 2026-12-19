---
name: IsEntityOnTrainTrack
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityOnTrainTrack

Tests whether the entity is on a train track.

```lua
IsEntityOnTrainTrack(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity is on a train track.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityOnTrainTrack(PlayerPedId()))
```

See also: GetIsAnimal
