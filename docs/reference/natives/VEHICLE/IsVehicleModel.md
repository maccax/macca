---
name: IsVehicleModel
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleModel

Checks whether the vehicle uses the specified model.

```lua
IsVehicleModel(vehicle: Vehicle, modelId: Model): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

true if the vehicle uses the specified model, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleModel(GetVehiclePedIsUsing(PlayerPedId()), 0))
```
