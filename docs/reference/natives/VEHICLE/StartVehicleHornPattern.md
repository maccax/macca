---
name: StartVehicleHornPattern
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# StartVehicleHornPattern

Asks the vehicle to sound the selected horn pattern.

```lua
StartVehicleHornPattern(vehicle: Vehicle, pattern: Hash): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `pattern` (Hash): Hash of a valid horn pattern.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StartVehicleHornPattern(GetVehiclePedIsUsing(PlayerPedId()), pattern)
```
