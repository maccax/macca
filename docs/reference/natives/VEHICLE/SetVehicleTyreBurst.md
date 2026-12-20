---
name: SetVehicleTyreBurst
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleTyreBurst

Bursts a tyre.

```lua
SetVehicleTyreBurst(vehicle: Vehicle, wheelIndex: integer, onRim: boolean, damage: number = 1000): void
```

## Parameters

- `vehicle` (Vehicle): The vehicle.
- `wheelIndex` (integer): Wheel index from 0 to 7.
- `onRim` (boolean): true: the tyre comes off the rim.
- `damage` (number): Health taken from the tyre, which has 1000.

## Returns

No return value.

## Notes

Client only. Seen in game on 20/12/2026. Does nothing when the tyres of the vehicle cannot burst (SetVehicleTyresCanBurst). Known problem: the very first call on a new vehicle does nothing, the next one bursts the tyre.

## Example

```lua
SetVehicleTyreBurst(vehicle, 0, false, 1000.0)
```

See also: IsVehicleTyreBurst, SetVehicleTyreFixed, SetVehicleTyresCanBurst
