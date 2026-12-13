---
name: Unnamed_13734
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# Unnamed_13734

Resolves the vehicle and updates a caller-owned record using the vehicle component.

```lua
Unnamed_13734(vehicle: Vehicle, record: in/out pointer): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.
- `record` (in/out pointer): Mutable storage in position 2. Its exact role is unresolved. The observed memory access extends at least 8 bytes from the base.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

See also: GetVehicleMaxNumberOfPassengers, GetVehicleAvailableSeatCount

Nobody knows its real name yet: `Unnamed_13734` is a placeholder. An idea? Open an issue.
