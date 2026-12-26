---
name: RollUpWindow
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# RollUpWindow

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Rolls up the selected window.

```lua
RollUpWindow(vehicle: Vehicle, windowIndex: integer): void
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
RollUpWindow(GetVehiclePedIsUsing(PlayerPedId()), windowIndex)
```
