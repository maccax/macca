---
name: SetBlipCoords
kind: native
category: MAP
status: experimental
confidence: strong
---

# SetBlipCoords

Moves a map marker to a world position and reports acceptance.

```lua
SetBlipCoords(blip: integer, position: vector3): boolean
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.
- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only.

See also: DoesBlipExist, RemoveBlip, BlipAddModifier, SetBlipSprite
