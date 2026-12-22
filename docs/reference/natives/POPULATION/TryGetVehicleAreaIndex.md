---
name: TryGetVehicleAreaIndex
kind: native
category: POPULATION
status: experimental
confidence: strong
---

# TryGetVehicleAreaIndex

Looks for the vehicle's associated area. Writes an integer on success. The result may not be ready immediately.

```lua
TryGetVehicleAreaIndex(vehicleLive: Vehicle): (boolean, integer)
```

## Parameters

- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

- `result` (boolean): Looks for the vehicle's associated area. Writes an integer on success. The result may not be ready immediately.
- `areaResult` (integer): Four-byte result written on success. Keep the full integer.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetVehicleAreaIndex(vehicleLive)
```
