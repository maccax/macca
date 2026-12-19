---
name: SetNitrousLevel
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetNitrousLevel

Sets the remaining nitrous charge as a fraction of the vehicle's nitrous capacity.

```lua
SetNitrousLevel(vehicle: Vehicle, nitrousFraction: number): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `nitrousFraction` (number): Charge as a fraction of rated capacity. 1.0 refills the charge. No clamp was established.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetNitrousLevel(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```

See also: SetVehicleMod, HasNitrous
