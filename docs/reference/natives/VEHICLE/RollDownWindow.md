---
name: RollDownWindow
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# RollDownWindow

Rolls down the selected window.

```lua
RollDownWindow(vehicle: Vehicle, windowIndex: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `windowIndex` (integer): Window index from 0 to 11, depending on the model.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- windowIndex: window index from 0 to 11, depending on the model
RollDownWindow(GetVehiclePedIsUsing(PlayerPedId()), windowIndex)
```
