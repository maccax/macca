---
name: SetSecondaryPedDensityMultiplierThisFrame
kind: native
category: PED
status: stable
confidence: guess
---

# SetSecondaryPedDensityMultiplierThisFrame

Sets a secondary pedestrian density multiplier for the current frame.

```lua
SetSecondaryPedDensityMultiplierThisFrame(multiplier: number): void
```

## Parameters

- `multiplier` (number): Unitless secondary pedestrian multiplier. The population subset affected is unknown.

## Returns

No return value.

## Notes

Not available in game yet: the scripting layer still refuses this per-frame call. Client only. Repeat on each frame while the override is wanted. Local population limits can also affect the result.

## Example

```lua
CreateThread(function()
    for frame = 1, 60 do
        SetSecondaryPedDensityMultiplierThisFrame(0.5)
        Wait(0)
    end
end)
```

See also: SetPedDensityMultiplierThisFrame, SetPedSegmentDensityMultiplierThisFrame
