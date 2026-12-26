---
name: AddVegModifierZone
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# AddVegModifierZone

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a vegetation modifier using the shape of an existing zone.

```lua
AddVegModifierZone(zone: integer, modifierFlags: integer = 2, layerFlags: integer, ownerData: bytes[16]): integer
```

## Parameters

- `zone` (integer): Identifier for the existing volume that provides the zone shape.
- `modifierFlags` (integer): Vegetation modification flags. Bit values may be combined. The role of each bit is not confirmed yet. Seen in the game: 2.
- `layerFlags` (integer): Vegetation layer or category mask. Individual bit meanings are not confirmed yet. Seen in the game: 288.
- `ownerData` (bytes[16]): 16-byte block. A nonzero value requests registration with an unidentified owner.

## Returns

Vegetation modifier handle, or -1 if the volume cannot be resolved.

See also: RemoveVegModifierSphere, AddVegModifierSphere
