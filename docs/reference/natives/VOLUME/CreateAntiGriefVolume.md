---
name: CreateAntiGriefVolume
kind: native
category: VOLUME
status: experimental
confidence: probable
---

# CreateAntiGriefVolume

Creates a protection volume and returns its handle, or -1 if creation is unavailable.

```lua
CreateAntiGriefVolume(shapeHash: Hash, center: vector3, rotation: vector3, scale: vector3): integer
```

## Parameters

- `shapeHash` (Hash): 32-bit key selecting the volume's geometric primitive.
- `center` (vector3): World-space location as x, y and z in world distance units.
- `rotation` (vector3): Rotation about the three local axes, in radians. The axis order is unconfirmed.
- `scale` (vector3): Scale along the volume's three local axes. How each component maps to full or half extents depends on the shape.

## Returns

A handle for the newly created volume.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
