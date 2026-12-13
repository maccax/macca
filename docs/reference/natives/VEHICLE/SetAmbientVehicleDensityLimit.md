---
name: SetAmbientVehicleDensityLimit
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetAmbientVehicleDensityLimit

Sets the persistent density cap for traffic.

```lua
SetAmbientVehicleDensityLimit(maximum: number): void
```

## Parameters

- `maximum` (number): Persistent density cap as a fraction. 1.0 restores the normal cap.

## Returns

No return value.

## Notes

Client only. The cap persists across frames until changed or cleared.

## Example

```lua
SetAmbientVehicleDensityLimit(0.5)
```

See also: SetParkedVehicleDensityLimit, SetVehicleDensityLimits
