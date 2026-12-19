---
name: SetVehicleLodMultiplier
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleLodMultiplier

Changes the vehicle's level-of-detail multiplier.

```lua
SetVehicleLodMultiplier(vehicle: Vehicle, multiplier: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `multiplier` (number): Unitless scale factor for the detail setting.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleLodMultiplier(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```
