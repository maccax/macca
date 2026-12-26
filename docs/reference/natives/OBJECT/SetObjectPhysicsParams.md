---
name: SetObjectPhysicsParams
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# SetObjectPhysicsParams

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets physical simulation parameters for a supported object.

```lua
SetObjectPhysicsParams(object: Object, mass: number, gravityFactor: number, linearCoefficients: vector3, angularCoefficients: vector3, physicalValue: number, maxAngularSpeed: number, buoyancy: number): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `mass` (number): Proposed mass or gravity scaling setting. Exact units and sentinel handling are not confirmed yet.
- `gravityFactor` (number): Proposed mass or gravity scaling setting. Exact units and sentinel handling are not confirmed yet.
- `linearCoefficients` (vector3): Three proposed linear or angular physics coefficients. The per-component units are not confirmed yet.
- `angularCoefficients` (vector3): Three proposed linear or angular physics coefficients. The per-component units are not confirmed yet.
- `physicalValue` (number): Additional scalar for the physics body. Its unit and useful range are not confirmed yet.
- `maxAngularSpeed` (number): Additional scalar for the physics body. Its unit and useful range are not confirmed yet.
- `buoyancy` (number): Additional scalar for the physics body. Its unit and useful range are not confirmed yet.

## Returns

No return value.

## Notes

Experimental client call.
