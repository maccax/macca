---
name: GetEntityWorldPositionOfDimensions
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityWorldPositionOfDimensions

Writes two world positions describing the bounds of the entity.

```lua
GetEntityWorldPositionOfDimensions(entity: Entity): (vector3, vector3)
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

- `minOut` (vector3): First corner in world space.
- `maxOut` (vector3): Opposite corner in world space.

## Notes

Client only. Checked in game on 19/12/2026: the two corners of a parked car, in the world.

## Example

```lua
local minOut, maxOut = GetEntityWorldPositionOfDimensions(PlayerPedId())
print(minOut, maxOut)
```

See also: GetEntityForwardVector, GetWorldPositionOfEntityBone
