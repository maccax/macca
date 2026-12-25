---
name: GetEntityRotationVelocity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityRotationVelocity

Returns angular velocity in world axes, or a zero vector without physics data.

```lua
GetEntityRotationVelocity(entity: Entity): vector3
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

Returns angular velocity in world axes, or a zero vector without physics data.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetEntityRotationVelocity(PlayerPedId()))
```
