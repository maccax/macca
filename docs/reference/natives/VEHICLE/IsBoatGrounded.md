---
name: IsBoatGrounded
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# IsBoatGrounded

Checks whether the boat is grounded.

```lua
IsBoatGrounded(vehicle: Vehicle, probeTuning: number, depthTuning: number): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `probeTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include 0.
- `depthTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include -1, 3.

## Returns

true if the boat is grounded, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsBoatGrounded(GetVehiclePedIsUsing(PlayerPedId()), 1.0, 1.0))
```
