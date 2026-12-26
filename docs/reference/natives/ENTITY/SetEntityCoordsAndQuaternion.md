---
name: SetEntityCoordsAndQuaternion
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# SetEntityCoordsAndQuaternion

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a position and quaternion rotation for an entity. An additional float accompanies the transform.

```lua
SetEntityCoordsAndQuaternion(entity: Entity, position: vector3, rotationX: number, rotationY: number, rotationZ: number, rotationW: number, transformSetting: number): void
```

## Parameters

- `entity` (Entity): Live entity handle.
- `position` (vector3): World position.
- `rotationX` (number): X component of the unit quaternion.
- `rotationY` (number): Y component of the unit quaternion.
- `rotationZ` (number): Z component of the unit quaternion.
- `rotationW` (number): Scalar component of the unit quaternion. Use 1 with three zero components for the identity rotation.
- `transformSetting` (number): Float stored with the transform. Its unit is unknown.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetEntityCoordsAndQuaternion(entity, position, rotationX, rotationY, rotationZ, rotationW, transformSetting)
```
