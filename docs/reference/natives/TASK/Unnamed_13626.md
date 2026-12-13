---
name: Unnamed_13626
kind: native
category: TASK
status: experimental
confidence: guess
---

# Unnamed_13626

Prepares a vehicle task using a reference, a destination-related value, a floating-point setting and selectors.

```lua
Unnamed_13626(vehicle: Vehicle, mode: integer, destination: bytes[16], value: number, flags: integer): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle. An observed input source supplies a vehicle.
- `mode` (integer): Processing mode. The full mapping is unconfirmed. Observed values (5, 6, 4, 1, 2, 3).
- `destination` (bytes[16]): Opaque by-value data in position 3. Its exact role is unresolved.
- `value` (number): Single-precision number in position 4. Its exact role is unresolved. Unit unconfirmed. Observed values (35, 256, 0, 80).
- `flags` (integer): Signed 32-bit integer in position 5. Its exact role is unresolved. Observed values (1675267, 0).

## Returns

No return value.

## Notes

Experimental client call.

See also: TaskVehicleDriveToDestination

Nobody knows its real name yet: `Unnamed_13626` is a placeholder. An idea? Open an issue.
