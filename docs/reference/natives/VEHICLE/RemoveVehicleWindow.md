---
name: RemoveVehicleWindow
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RemoveVehicleWindow

Removes the selected vehicle window.

```lua
RemoveVehicleWindow(vehicle: Vehicle, windowIndex: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `windowIndex` (integer): Index of a window fitted to the vehicle. Observed values include 2, 3.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveVehicleWindow(GetVehiclePedIsUsing(PlayerPedId()), 2)
```
