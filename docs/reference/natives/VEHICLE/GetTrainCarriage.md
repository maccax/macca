---
name: GetTrainCarriage
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetTrainCarriage

Returns the requested carriage of the train.

```lua
GetTrainCarriage(vehicle: Vehicle, carriageIndex: integer): Vehicle
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `carriageIndex` (integer): Index of the car within the train or configuration. Observed values include 1.

## Returns

The requested carriage of the train.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTrainCarriage(GetVehiclePedIsUsing(PlayerPedId()), 0))
```
