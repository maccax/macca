---
name: ApplyForceToEntityCenterOfMass
kind: native
category: PHYSICS
status: stable
confidence: strong
---

# ApplyForceToEntityCenterOfMass

Applies a force at the entity's center of mass.

```lua
ApplyForceToEntityCenterOfMass(entity: Entity, forceType: integer, force: vector3, localForce: boolean, scaleByMass: boolean, applyToChildren: boolean): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `forceType` (integer): Force mode. Mode 1 is used for an impulse. The full list of modes is unconfirmed.
- `force` (vector3): Force components along x, y and z. The scale depends on the force mode.
- `localForce` (boolean): true interprets the force along the entity's axes, false in world axes.
- `scaleByMass` (boolean): true requests mass scaling, false leaves that scaling off.
- `applyToChildren` (boolean): Whether to include child entities. Propagation depends on the attachment.

## Returns

No return value.

## Notes

Client only. The force mode determines the response. A unit for all modes has not been established.

## Example

```lua
local function pushForward(entity)
    ApplyForceToEntityCenterOfMass(entity, 1, vector3(0, 1, 0), true, true, false)
end
```

See also: ApplyForceToEntity, SetVehicleForwardSpeed
