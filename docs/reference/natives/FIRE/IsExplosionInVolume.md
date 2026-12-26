---
name: IsExplosionInVolume
kind: native
category: FIRE
status: stable
confidence: strong
---

# IsExplosionInVolume

Checks for an explosion inside an existing scripted volume.

```lua
IsExplosionInVolume(volumeType: integer, volume: integer): boolean
```

## Parameters

- `volumeType` (integer): Explosion type to match, or -1 for any type. The supported named types are not confirmed yet.
- `volume` (integer): Existing scripted volume handle whose shape defines the search region.

## Returns

true when a matching explosion is contained in the volume.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsExplosionInVolume(0, 0))
```

See also: IsExplosionInSphere, IsExplosionInArea, IsExplosionActiveInArea
