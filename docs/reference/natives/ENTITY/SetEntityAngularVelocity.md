---
name: SetEntityAngularVelocity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityAngularVelocity

Sets the angular velocity of a dynamic entity.

```lua
SetEntityAngularVelocity(entity: Entity, angularVelocity: vector3): void
```

## Parameters

- `entity` (Entity): Entity to resolve.
- `angularVelocity` (vector3): Angular velocity vector, unit unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityAngularVelocity(PlayerPedId(), GetEntityCoords(PlayerPedId()))
```
