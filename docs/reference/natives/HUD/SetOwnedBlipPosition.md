---
name: SetOwnedBlipPosition
kind: native
category: HUD
status: stable
confidence: strong
---

# SetOwnedBlipPosition

Changes the coordinates of a blip component owned by the current thread. Returns false if rejected.

```lua
SetOwnedBlipPosition(blip: integer, position: vector3): boolean
```

## Parameters

- `blip` (integer): An existing map blip.
- `position` (vector3): World position.

## Returns

Changes the coordinates of a blip component owned by the current thread. Returns false if rejected.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
print(SetOwnedBlipPosition(blip, GetEntityCoords(PlayerPedId())))
```
