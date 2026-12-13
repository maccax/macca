---
name: IsExplosionInVolume
kind: native
category: FIRE
status: experimental
confidence: strong
---

# IsExplosionInVolume

Checks for an explosion inside an existing scripted volume.

```lua
IsExplosionInVolume(volumeType: integer, volume: integer): boolean
```

## Parameters

- `volumeType` (integer): Explosion type to match, or -1 for any type. The supported named types are unconfirmed.
- `volume` (integer): Existing scripted volume handle whose shape defines the search region.

## Returns

true when a matching explosion is contained in the volume.

## Notes

Client only.

See also: IsExplosionInSphere, IsExplosionInArea, IsExplosionActiveInArea
