---
name: SetPlayerSwitchTransform
kind: native
category: TASK
status: experimental
confidence: probable
---

# SetPlayerSwitchTransform

Applies a transform and two settings to the current change of character, except a short one.

```lua
SetPlayerSwitchTransform(position: vector3, rotation: vector3, firstSetting: number, secondSetting: number, rotationOrder: integer): void
```

## Parameters

- `position` (vector3): World position.
- `rotation` (vector3): Rotation in the specified order.
- `firstSetting` (number): First floating point transition setting.
- `secondSetting` (number): Second floating point transition setting.
- `rotationOrder` (integer): Valid rotation order, 2 observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local above = GetEntityCoords(PlayerPedId()) + vector3(0.0, 0.0, 80.0)
SetPlayerSwitchTransform(above, vector3(-90.0, 0.0, 0.0), 1.0, 1.0, 2)
```
