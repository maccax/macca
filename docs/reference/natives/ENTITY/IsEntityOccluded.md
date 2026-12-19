---
name: IsEntityOccluded
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityOccluded

Tests whether the visibility system considers the entity occluded.

```lua
IsEntityOccluded(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the visibility system considers the entity occluded.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityOccluded(PlayerPedId()))
```

See also: IsEntityOnScreen, IsTrackedEntityVisible, SetEntityAsMissionEntity
