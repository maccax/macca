---
name: GetEntityQuaternion
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityQuaternion

Writes the entity's orientation quaternion. Leaves all outputs unchanged if the entity cannot be found.

```lua
GetEntityQuaternion(entity: Entity): (number, number, number, number)
```

## Parameters

- `entity` (Entity): Live entity handle.

## Returns

- `xOut` (number): Receives the X component of the quaternion.
- `yOut` (number): Receives the Y component of the quaternion.
- `zOut` (number): Receives the Z component of the quaternion.
- `wOut` (number): Receives the scalar W component of the quaternion.

## Notes

Client only. Checked in game on 22/12/2026: the four numbers in the order x, y, z, w, right for the heading of the car.

## Example

```lua
local xOut, yOut, zOut, wOut = GetEntityQuaternion(PlayerPedId())
print(xOut, yOut, zOut, wOut)
```
