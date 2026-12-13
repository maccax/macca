---
name: BlipAddForCoords
kind: native
category: MAP
status: experimental
confidence: strong
---

# BlipAddForCoords

Creates a styled marker at a world position and returns its handle.

```lua
BlipAddForCoords(styleHash: Hash, position: vector3): integer
```

## Parameters

- `styleHash` (Hash): Name key of a map marker style. Observed examples include 0xC8A4C90E, 0xE4229E31, 0x1985F6BB.
- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

A handle for the new map marker.

## Notes

Client only.

See also: DoesBlipExist, RemoveBlip, BlipAddModifier, SetBlipSprite
