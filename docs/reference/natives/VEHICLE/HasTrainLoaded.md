---
name: HasTrainLoaded
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# HasTrainLoaded

Checks whether the train is loaded.

```lua
HasTrainLoaded(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

true if the train is loaded, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasTrainLoaded(GetVehiclePedIsUsing(PlayerPedId())))
```
