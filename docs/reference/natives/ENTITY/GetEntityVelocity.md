---
name: GetEntityVelocity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityVelocity

Returns the entity's velocity components in metres per second.

```lua
GetEntityVelocity(entity: Entity, componentIndex: integer = -1): vector3
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `componentIndex` (integer): -1 reads velocity at the entity reference point. Other component indices are not confirmed yet. Default is -1.

## Returns

The entity's velocity components in metres per second.

## Notes

Client only. In metres per second. Checked in game on 19/12/2026 on a moving car.

## Example

```lua
local v = GetEntityVelocity(PlayerPedId(), -1)
print(v.x, v.y, v.z)
```

See also: SetEntityVelocity, GetEntitySpeed, ApplyForceToEntity, GetEntityForwardVector, GetEntitySpeedVector
