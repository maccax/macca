---
name: Unnamed_14736
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# Unnamed_14736

Selects a component on the vehicle and passes a mode and code to its update routine. Mode values above 2 fall back to 0.

```lua
Unnamed_14736(vehicle: Vehicle, componentId: integer, mode: uint32, code: integer): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.
- `componentId` (integer): Signed 32-bit integer in position 2. Its exact role is unresolved.
- `mode` (uint32): Processing mode. The full mapping is unconfirmed. Observed values (0).
- `code` (integer): Signed 32-bit integer in position 4. Its exact role is unresolved. Observed values (0).

## Returns

No return value.

## Notes

Experimental client call.

See also: ClearParkedVehicleDensityLimit, ClearVehicleDensityLimits

Nobody knows its real name yet: `Unnamed_14736` is a placeholder. An idea? Open an issue.
