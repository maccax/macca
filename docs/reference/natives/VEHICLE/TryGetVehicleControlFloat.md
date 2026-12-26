---
name: TryGetVehicleControlFloat
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# TryGetVehicleControlFloat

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, value = TryGetVehicleControlFloat(GetVehiclePedIsUsing(PlayerPedId()), 0)
print(result, value)
```
