---
name: HasVehicleDriveTaskProgressed
kind: native
category: TASK
status: stable
confidence: strong
---

# HasVehicleDriveTaskProgressed

Checks whether driving has passed its initial stages. Arrival needs a separate check.

```lua
HasVehicleDriveTaskProgressed(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

True if driving has progressed beyond the initial stages, without implying arrival.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasVehicleDriveTaskProgressed(GetVehiclePedIsUsing(PlayerPedId())))
```
