---
name: GetIsAnimal
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetIsAnimal

Tests whether the entity represents an animal.

```lua
GetIsAnimal(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity represents an animal.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetIsAnimal(PlayerPedId()))
```

See also: GetIsBird, GetEntityCarryingFlag, IsEntityOnTrainTrack
