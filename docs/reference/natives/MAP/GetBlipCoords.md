---
name: GetBlipCoords
kind: native
category: MAP
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetBlipCoords(0))
```

See also: DoesBlipExist, RemoveBlip, BlipAddModifier, SetBlipSprite
