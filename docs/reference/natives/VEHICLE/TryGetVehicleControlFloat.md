---
name: TryGetVehicleControlFloat
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# TryGetVehicleControlFloat

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a vehicle control as a floating-point value. Returns true on a type match.

```lua
TryGetVehicleControlFloat(vehicle: Vehicle, controlId: int64): (boolean, number)
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `controlId` (int64): Control ID made of two 32-bit words.

## Returns

- `result` (boolean): Reads a vehicle control as a floating-point value. Returns true on a type match.
- `value` (number): Four-byte output written on a type match.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetVehicleControlFloat(vehicle, controlId)
```
