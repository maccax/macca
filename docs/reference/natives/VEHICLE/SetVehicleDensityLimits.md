---
name: SetVehicleDensityLimits
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleDensityLimits

Sets persistent density caps for moving and parked vehicles together.

```lua
SetVehicleDensityLimits(maximum: number): void
```

## Parameters

- `maximum` (number): Persistent density cap as a fraction. 1.0 restores the normal cap.

## Returns

No return value.

## Notes

Client only. The cap persists across frames until changed or cleared.

## Example

```lua
SetVehicleDensityLimits(0.5)
```

See also: SetAmbientVehicleDensityLimit, SetParkedVehicleDensityMultiplierThisFrame
