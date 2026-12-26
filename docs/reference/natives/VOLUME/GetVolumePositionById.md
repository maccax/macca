---
name: GetVolumePositionById
kind: native
category: VOLUME
status: stable
confidence: strong
---

# GetVolumePositionById

Returns the position of the volume shape. A failed lookup returns the zero vector.

```lua
GetVolumePositionById(volumeId: integer): vector3
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.

## Returns

The volume shape's position, or the zero vector if lookup fails.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumePositionById(0))
```
