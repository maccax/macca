---
name: Unnamed_14736
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# Unnamed_14736

Selects a component on the vehicle and passes a mode and code to its update routine. Mode values above 2 fall back to 0.

```lua
Unnamed_14736(vehicle: Vehicle, componentId: integer, mode: uint32, code: integer): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.
- `componentId` (integer): Index or key of the component to update.
- `mode` (uint32): Processing mode. The full mapping is unconfirmed.
- `code` (integer): Code passed with the mode, zero observed.

## Returns

No return value.

## Notes

Experimental client call.

See also: ClearParkedVehicleDensityLimit, ClearVehicleDensityLimits

Nobody knows its real name yet: `Unnamed_14736` is a placeholder. An idea? Open an issue.
