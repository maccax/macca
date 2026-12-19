---
name: SetObjectPhysicsParams
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# SetObjectPhysicsParams

Sets physical simulation parameters for a supported object.

```lua
SetObjectPhysicsParams(object: Object, mass: number, gravityFactor: number, linearCoefficients: vector3, angularCoefficients: vector3, physicalValue: number, maxAngularSpeed: number, buoyancy: number): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `mass` (number): Proposed mass or gravity scaling setting. Exact units and sentinel handling are unconfirmed.
- `gravityFactor` (number): Proposed mass or gravity scaling setting. Exact units and sentinel handling are unconfirmed.
- `linearCoefficients` (vector3): Three proposed linear or angular physics coefficients. The per-component units remain unconfirmed.
- `angularCoefficients` (vector3): Three proposed linear or angular physics coefficients. The per-component units remain unconfirmed.
- `physicalValue` (number): Additional scalar for the physics body. Its unit and useful range are unconfirmed.
- `maxAngularSpeed` (number): Additional scalar for the physics body. Its unit and useful range are unconfirmed.
- `buoyancy` (number): Additional scalar for the physics body. Its unit and useful range are unconfirmed.

## Returns

No return value.

## Notes

Experimental client call.
