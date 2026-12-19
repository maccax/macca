---
name: GetVehicleModKit
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleModKit

Returns the kit of a vehicle: the base that decides which parts it can take.

```lua
GetVehicleModKit(vehicle: Vehicle): Hash
```

## Parameters

- `vehicle` (Vehicle): Number of the vehicle.

## Returns

Key of the kit, 0 when the vehicle has none.

## Notes

Client only. Seen in game on 18/12/2026 in a workshop.

## Example

```lua
print(GetVehicleModKit(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: GetVehicleMod, SetVehicleMod
