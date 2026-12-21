---
name: GetNumberOfVehicleDoors
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetNumberOfVehicleDoors

Returns the number of registered vehicle doors, or zero if the list is missing.

```lua
GetNumberOfVehicleDoors(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Returns the number of registered vehicle doors, or zero if the list is missing.

## Notes

Client only. Checked in game on 21/12/2026: 6 for a four-door car: the bonnet and the boot count.

## Example

```lua
print(GetNumberOfVehicleDoors(GetVehiclePedIsUsing(PlayerPedId())))
```
