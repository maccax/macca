---
name: GetTrainCar
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetTrainCar

Returns the last vehicle in the train by following the links from the supplied vehicle. If it is already last, it is returned.

```lua
GetTrainCar(vehicle: Vehicle): Vehicle
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The associated train car reference.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTrainCar(GetVehiclePedIsUsing(PlayerPedId())))
```
