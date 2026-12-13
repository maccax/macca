---
name: GetBlipCoords
kind: native
category: MAP
status: experimental
confidence: strong
---

# GetBlipCoords

Returns the world position associated with the map marker.

```lua
GetBlipCoords(blip: integer): vector3
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.

## Returns

A three-component position in world coordinates.

## Notes

Client only.

See also: DoesBlipExist, RemoveBlip, BlipAddModifier, SetBlipSprite
