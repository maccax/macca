---
name: GetVehicleWheelsCanBreak
kind: native
category: VOLUME
status: stable
confidence: verified
---

# GetVehicleWheelsCanBreak

Checks whether the vehicle's wheels can break. Returns false if the vehicle or component is missing.

```lua
GetVehicleWheelsCanBreak(vehicleLive: Vehicle): boolean
```

## Parameters

- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

Checks whether the vehicle's wheels can break. Returns false if the vehicle or component is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleWheelsCanBreak(GetVehiclePedIsUsing(PlayerPedId())))
```
