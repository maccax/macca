---
name: SetBlipScale
kind: native
category: HUD
status: stable
confidence: strong
---

# SetBlipScale

Sets the display scale of a map blip and reports success.

```lua
SetBlipScale(blip: integer, scale: number): boolean
```

## Parameters

- `blip` (integer): Handle of the map blip to resize.
- `scale` (number): Dimensionless size multiplier.

## Returns

Whether the blip scale update succeeded.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a marker half as big
local blip = BlipAddForCoords('blip_style_activity_priority', GetEntityCoords(PlayerPedId()))
SetBlipScale(blip, 0.5)
```

See also: TriggerSonarBlip, SetCamControlsMiniMapHeading
