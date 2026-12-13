---
name: AddVegModifierZone
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# AddVegModifierZone

Creates a vegetation modifier using the shape of an existing zone.

```lua
AddVegModifierZone(zone: integer, modifierFlags: integer, layerFlags: integer, ownerData: bytes[16]): integer
```

## Parameters

- `zone` (integer): Identifier for the existing volume that provides the zone shape.
- `modifierFlags` (integer): Vegetation modification flags. Bit values may be combined. The role of each bit is unconfirmed. Observed value 2.
- `layerFlags` (integer): Vegetation layer or category mask. Individual bit meanings are unconfirmed. Observed value 288.
- `ownerData` (bytes[16]): 16-byte association record. All zeroes omit the optional association. Other record layouts are unconfirmed.

## Returns

Vegetation modifier handle, or −1 if the volume cannot be resolved.

See also: RemoveVegModifierSphere, AddVegModifierSphere
