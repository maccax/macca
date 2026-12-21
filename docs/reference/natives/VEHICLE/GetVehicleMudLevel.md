---
name: GetVehicleMudLevel
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleMudLevel

Returns the vehicle's mud level. The setting ranges from 0 to 1.

```lua
GetVehicleMudLevel(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Returns the vehicle's mud level. The setting ranges from 0 to 1.

## Notes

Client only. Checked in game on 21/12/2026: 0.8 after SetVehicleMudLevel(vehicle, 0.8).

## Example

```lua
print(GetVehicleMudLevel(GetVehiclePedIsUsing(PlayerPedId())))
```
