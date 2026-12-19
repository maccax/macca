---
name: GetCollisionIntensity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetCollisionIntensity

Returns the collision intensity reported for this entity, or zero if unavailable.

```lua
GetCollisionIntensity(entity: Entity): number
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The collision intensity reported for this entity, or zero if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCollisionIntensity(PlayerPedId()))
```
