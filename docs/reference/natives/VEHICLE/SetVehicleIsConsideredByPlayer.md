---
name: SetVehicleIsConsideredByPlayer
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleIsConsideredByPlayer

Controls whether the player can consider the vehicle as a candidate.

```lua
SetVehicleIsConsideredByPlayer(vehicle: Vehicle, considered: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `considered` (boolean): true marks the vehicle as eligible for consideration by the player. The affected interactions are not confirmed yet.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleIsConsideredByPlayer(vehicle, true) end
```

See also: SetVehicleFixed, SetVehicleWheelsCanBreak
