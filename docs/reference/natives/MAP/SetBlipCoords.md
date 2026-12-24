---
name: SetBlipCoords
kind: native
category: MAP
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
print(SetBlipCoords(blip, GetEntityCoords(PlayerPedId())))
```

See also: DoesBlipExist, RemoveBlip, BlipAddModifier, SetBlipSprite
