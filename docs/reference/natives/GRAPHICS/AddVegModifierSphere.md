---
name: AddVegModifierSphere
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# AddVegModifierSphere

Creates a spherical vegetation modifier centred on a world position.

```lua
AddVegModifierSphere(position: vector3, radius: number, modifierFlags: integer, layerFlags: integer, ownerData: bytes[16]): integer
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `radius` (number): Sphere or interaction radius in world metres. Use a nonnegative distance.
- `modifierFlags` (integer): Vegetation modification flags. Bit values may be combined. The role of each bit is unconfirmed.
- `layerFlags` (integer): Vegetation layer or category mask. Individual bit meanings are unconfirmed.
- `ownerData` (bytes[16]): 16-byte association record. All zeroes omit the optional association. Other record layouts are unconfirmed.

## Returns

Handle of the new vegetation modifier.

See also: AddVegModifierZone, RemoveVegModifierSphere
