---
name: AddVehicleStuckCheck
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# AddVehicleStuckCheck

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers the vehicle for stuck checks if a slot is free.

```lua
AddVehicleStuckCheck(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddVehicleStuckCheck(GetVehiclePedIsUsing(PlayerPedId()))
```
