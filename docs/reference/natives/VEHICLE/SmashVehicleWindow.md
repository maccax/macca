---
name: SmashVehicleWindow
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SmashVehicleWindow

Breaks a window of the vehicle.

```lua
SmashVehicleWindow(vehicle: Vehicle, windowIndex: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `windowIndex` (integer): The window, by its number: [numbers.md](../../numbers.md) has them, for example 0 (the windscreen).

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the windows and the windscreen shatter and the glass falls to the ground; indices without a window do nothing.

## Example

```lua
SmashVehicleWindow(GetVehiclePedIsUsing(PlayerPedId()), 0)
```
