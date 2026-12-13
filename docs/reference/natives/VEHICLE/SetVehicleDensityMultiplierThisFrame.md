---
name: SetVehicleDensityMultiplierThisFrame
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleDensityMultiplierThisFrame

Scales moving and parked vehicle population for this frame.

```lua
SetVehicleDensityMultiplierThisFrame(multiplier: number): void
```

## Parameters

- `multiplier` (number): Unitless population multiplier. 1 is normal density and 0 requests suppression for this frame.

## Returns

No return value.

## Notes

Client only. Macca holds the last value for 3 s when a frame is missed. Repeat on each frame while the override is wanted. Local population limits can also affect the result.

## Example

```lua
CreateThread(function()
    for frame = 1, 60 do
        SetVehicleDensityMultiplierThisFrame(0.5)
        Wait(0)
    end
end)
```

See also: SetParkedVehicleDensityMultiplierThisFrame, SetRandomVehicleDensityMultiplierThisFrame, SetRandomBoats
