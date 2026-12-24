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

Client only. Tried in the game on 24/12/2026: a plain van took the paint and the signs of a pest control company, a pick-up its load of tools. The same result as the preparation of CreateVehicle, on a vehicle that is already there.

## Example

```lua
-- client: the vehicle I am in, as the game prepares it
ApplyVehiclePreset(GetVehiclePedIsUsing(PlayerPedId()), GetHashKey('cypher_gellhornracers_filler_preset'))
```

See also: CreateVehicle
