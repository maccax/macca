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
SetDrawOrigin(x: number, y: number, z: number): void
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.

## Returns

No return value.

## Notes

Client only. Until ClearDrawOrigin. Behind the camera, nothing is drawn. Only texts follow it, not rectangles. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetDrawOrigin(120.0, -40.0, 9.0, 0)
BeginTextCommandDisplayText('STRING')
AddTextComponentSubstringPlayerName('Garage')
EndTextCommandDisplayText(0.0, 0.0)
ClearDrawOrigin()
```

See also: ClearDrawOrigin, GetScreenCoordFromWorldCoord
