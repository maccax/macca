---
name: SetDrawOrigin
kind: function
category: HUD
status: stable
confidence: verified
---

# SetDrawOrigin

Draws the next texts from a place in the world.

```lua
SetDrawOrigin(x: number, y: number, z: number, unused?: integer): void
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.
- `unused` (integer): The previous game had a fourth argument: it does nothing.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Until ClearDrawOrigin. Behind the camera, nothing is drawn. Only texts follow it, not rectangles. Seen in game on 20/12/2026.

## Example

```lua
SetDrawOrigin(120.0, -40.0, 9.0, 0)
BeginTextCommandDisplayText('STRING')
AddTextComponentSubstringPlayerName('Garage')
EndTextCommandDisplayText(0.0, 0.0)
ClearDrawOrigin()
```

See also: ClearDrawOrigin
