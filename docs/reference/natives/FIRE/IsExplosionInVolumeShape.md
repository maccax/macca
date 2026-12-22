---
name: IsExplosionInVolumeShape
kind: native
category: FIRE
status: stable
confidence: verified
---

# IsExplosionInVolumeShape

Checks whether the center of a matching explosion lies inside the volume shape.

```lua
IsExplosionInVolumeShape(explosionType: integer, volumeId: integer): boolean
```

## Parameters

- `explosionType` (integer): Explosion type, minus one for all. Stay between minus one and 67.
- `volumeId` (integer): Existing volume ID.

## Returns

Checks whether the center of a matching explosion lies inside the volume shape.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsExplosionInVolumeShape(0, 0))
```
