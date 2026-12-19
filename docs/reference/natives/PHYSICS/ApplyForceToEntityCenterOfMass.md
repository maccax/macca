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

- `entity` (Entity): An entity that exists: Macca refuses the call otherwise.
- `forceType` (integer): 0 a force at the center of mass; 1 an impulse; 4 makes the entity turn; 5 an impulse that makes it turn. The others do nothing.
- `force` (vector3): Vector to apply. Its scale depends on the mode.
- `localForce` (boolean): False uses world axes. True uses the entity's axes.
- `scaleByMass` (boolean): true takes the mass into account (for 4 and 5, axis by axis).
- `applyToChildren` (boolean): true applies the same force to the entities attached to it.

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
