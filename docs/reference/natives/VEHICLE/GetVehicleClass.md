---
name: GetVehicleClass
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetVehicleClass

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the vehicle class from 0 to 31. Zero can also indicate failure.

```lua
GetVehicleClass(vehicle: Vehicle): uint32
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Returns the vehicle class from 0 to 31. Zero can also indicate failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetVehicleClass(GetVehiclePedIsUsing(PlayerPedId())))
```
