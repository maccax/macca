---
name: IsVehicleRepeatedInAreaGroup
kind: native
category: PLAYER
status: stable
confidence: verified
---

# IsVehicleRepeatedInAreaGroup

Checks whether a group in the vehicle's zone contains at least two references to that vehicle.

```lua
IsVehicleRepeatedInAreaGroup(vehicleLive: Vehicle): boolean
```

## Parameters

- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

Checks whether a group in the vehicle's zone contains at least two references to that vehicle.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleRepeatedInAreaGroup(GetVehiclePedIsUsing(PlayerPedId())))
```
