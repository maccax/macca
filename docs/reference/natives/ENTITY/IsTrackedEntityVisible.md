---
name: IsTrackedEntityVisible
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsTrackedEntityVisible

Tests whether the tracked entity is currently reported visible.

```lua
IsTrackedEntityVisible(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the tracked entity is currently reported visible.

## Notes

Client only. Request visibility tracking before interpreting the result. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsTrackedEntityVisible(PlayerPedId()))
```

See also: WouldEntityBeOccluded, IsEntityOccluded, GetIsAnimal
