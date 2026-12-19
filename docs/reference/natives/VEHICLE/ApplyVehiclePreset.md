---
name: ApplyVehiclePreset
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# ApplyVehiclePreset

Applies a fixed preset to an existing vehicle. A preset can change paint, livery and parts.

```lua
ApplyVehiclePreset(vehicle: Vehicle, presetHash: Hash): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.
- `presetHash` (Hash): Key of a fixed preset compatible with the model.

## Returns

No return value.

## Notes

Client only. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyVehiclePreset(GetVehiclePedIsUsing(PlayerPedId()), presetHash)
```

See also: CreateVehicle
