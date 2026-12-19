---
name: GetVehiclePedIsUsing
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehiclePedIsUsing

Returns the vehicle occupied by the ped or found through its transport task, or 0 on foot without a target.

```lua
GetVehiclePedIsUsing(ped: Ped, includeTarget: boolean = false): Vehicle
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `includeTarget` (boolean): true also searches the ped's transport task target if it has no current vehicle. Default is false.

## Returns

The vehicle occupied by the ped or found through its transport task, or 0 on foot without a target.

## Notes

Client and server.

## Example

```lua
print(GetVehiclePedIsUsing(PlayerPedId()))
```

See also: TaskWarpPedIntoVehicle, GetVehicleMaxNumberOfPassengers, IsPedInAnyVehicle, IsPedSittingInAnyVehicle
