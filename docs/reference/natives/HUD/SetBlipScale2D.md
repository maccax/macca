---
name: SetBlipScale2D
kind: native
category: HUD
status: stable
confidence: verified
---

# SetBlipScale2D

Sets horizontal and vertical blip scale separately. Returns false for a missing blip.

```lua
SetBlipScale2D(blip: integer, xScale: number, yScale: number): boolean
```

## Parameters

- `blip` (integer): An existing map blip.
- `xScale` (number): Horizontal scale.
- `yScale` (number): Vertical scale.

## Returns

Sets horizontal and vertical blip scale separately. Returns false for a missing blip.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
print(SetBlipScale2D(blip, 1.0, 1.0))
```
