---
name: SetScenarioPedDensityMultiplierThisFrame
kind: native
category: PED
status: stable
confidence: guess
---

# SetScenarioPedDensityMultiplierThisFrame

Sets a secondary pedestrian density multiplier for the current frame.

```lua
SetScenarioPedDensityMultiplierThisFrame(multiplier: number): void
```

## Parameters

- `multiplier` (number): Unitless secondary pedestrian multiplier. The population subset affected is unknown.

## Returns

No return value.

## Notes

Called in game without error on 20/12/2026, but its effect was not seen there. Client only. Repeat on each frame while the override is wanted. Local population limits can also affect the result.

## Example

```lua
CreateThread(function()
    for frame = 1, 60 do
        SetScenarioPedDensityMultiplierThisFrame(0.5)
        Wait(0)
    end
end)
```

See also: SetPedDensityMultiplierThisFrame, SetAmbientPedDensityMultiplierThisFrame
