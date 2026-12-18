---
name: SetAmbientPedDensityMultiplierThisFrame
kind: native
category: PED
status: stable
confidence: probable
---

# SetAmbientPedDensityMultiplierThisFrame

Scales pedestrian density on population segments for the current frame.

```lua
SetAmbientPedDensityMultiplierThisFrame(multiplier: number): void
```

## Parameters

- `multiplier` (number): Unitless population multiplier. 1 is normal density and 0 requests suppression for this frame.

## Returns

No return value.

## Notes

Not available in game yet: the scripting layer still refuses this per-frame call. Client only. Repeat on each frame while the override is wanted. Local population limits can also affect the result.

## Example

```lua
CreateThread(function()
    for frame = 1, 60 do
        SetAmbientPedDensityMultiplierThisFrame(0.5)
        Wait(0)
    end
end)
```

See also: SetScenarioPedDensityMultiplierThisFrame, SetPedDensityMultiplierThisFrame, GetNumFreeSlotsInPedPool
