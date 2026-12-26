---
name: GetEntityRotationVelocity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityRotationVelocity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
