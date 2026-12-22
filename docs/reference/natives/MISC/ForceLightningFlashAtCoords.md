---
name: ForceLightningFlashAtCoords
kind: native
category: MISC
status: stable
confidence: strong
---

# ForceLightningFlashAtCoords

Makes a lightning bolt fall at a place.

```lua
ForceLightningFlashAtCoords(position: vector3): void
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

No direct return value.

## Notes

Client only. Seen in game on 23/12/2026: a real lightning bolt falls there about one second after the call, with its light, its sound and a fire that bursts. It pushes what it touches: aim away from the players. ForceLightningFlash() is the flash alone, in the sky.

## Example

```lua
ForceLightningFlashAtCoords(GetEntityCoords(PlayerPedId()))
```
