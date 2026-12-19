---
name: IsEntityUpsideDown
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityUpsideDown

Tests whether the entity's orientation meets the upside-down threshold.

```lua
IsEntityUpsideDown(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity's orientation meets the upside-down threshold.

## Notes

Client only. The upright component threshold is 0.3 inclusive. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityUpsideDown(PlayerPedId()))
```
