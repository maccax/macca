---
name: GetTrainCarriageTrailerNumber
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetTrainCarriageTrailerNumber

Returns the number of vehicles in the train, including the first one. Returns zero if no compatible train is found.

```lua
GetTrainCarriageTrailerNumber(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The number of vehicles in the train, the first one included; 0 when there is no such train.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTrainCarriageTrailerNumber(GetVehiclePedIsUsing(PlayerPedId())))
```
