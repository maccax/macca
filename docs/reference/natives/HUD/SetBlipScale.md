---
name: SetBlipScale
kind: native
category: HUD
status: experimental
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

Client only.

See also: TriggerSonarBlip, SetCamControlsMiniMapHeading
