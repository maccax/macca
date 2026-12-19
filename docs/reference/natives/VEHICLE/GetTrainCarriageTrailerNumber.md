---
name: GetTrainCarriageTrailerNumber
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetTrainCarriageTrailerNumber

Returns the train carriage's trailer number.

```lua
GetTrainCarriageTrailerNumber(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The train carriage's trailer number.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTrainCarriageTrailerNumber(GetVehiclePedIsUsing(PlayerPedId())))
```
