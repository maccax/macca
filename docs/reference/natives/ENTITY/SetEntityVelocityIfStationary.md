---
name: SetEntityVelocityIfStationary
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityVelocityIfStationary

Sets the requested velocity only when linear velocity is exactly zero. Ignores a zero velocity request.

```lua
SetEntityVelocityIfStationary(entity: Entity, velocity: vector3): void
```

## Parameters

- `entity` (Entity): Live entity handle.
- `velocity` (vector3): Requested linear velocity along the three world axes.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: a stopped car gets the speed asked for.

## Example

```lua
SetEntityVelocityIfStationary(PlayerPedId(), GetEntityCoords(PlayerPedId()))
```
