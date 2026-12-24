---
name: SetDisableSuperdummy
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetDisableSuperdummy

Keeps the full physics of a vehicle that is far from the player.

```lua
SetDisableSuperdummy(vehicle: Vehicle, disabled: boolean = true): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to act on. Use the actual vehicle handle.
- `disabled` (boolean): true keeps its full physics, false lets the game simplify it again.

## Returns

No return value.

## Notes

Client only. Far from the player, the game simplifies vehicles, and they lose speed in bends. Checked in game on 20/12/2026: the same car driven by a ped covers 895 m in 32 s with true, 595 m without it. Keep it for the few vehicles that need it: full physics costs more.

## Example

```lua
-- a race car driven by a ped, far from the player
local function racing(car)
    SetDisableSuperdummy(car, true)
end
```
