---
name: CreateAntiGriefVolume
kind: native
category: VOLUME
status: stable
confidence: strong
---

# CreateAntiGriefVolume

Creates a protection volume and returns its handle, or -1 if creation is unavailable.

```lua
CreateAntiGriefVolume(shapeHash: Hash, center: vector3, rotation: vector3, scale: vector3): integer
```

## Parameters

- `shapeHash` (Hash): 32-bit key selecting the volume's geometric primitive.
- `center` (vector3): World-space location as x, y and z in world distance units.
- `rotation` (vector3): Rotation about the three local axes, in degrees. The axis order is unconfirmed.
- `scale` (vector3): Scale along the volume's three local axes. How each component maps to full or half extents depends on the shape.

## Returns

A handle for the newly created volume.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- ten metres by ten, four metres high, around the player
local zone = CreateAntiGriefVolume('volBox', GetEntityCoords(PlayerPedId()), vector3(0.0, 0.0, 0.0), vector3(10.0, 10.0, 4.0))
print(zone)
```
