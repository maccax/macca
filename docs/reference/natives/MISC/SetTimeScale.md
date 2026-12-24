---
name: SetTimeScale
kind: native
category: MISC
status: stable
confidence: verified
---

# SetTimeScale

Sets the simulation time multiplier. A value of 1 selects normal speed.

```lua
SetTimeScale(timeScale: number): void
```

## Parameters

- `timeScale` (number): Unitless speed multiplier. Values 0.1 and 0.5 slow time. A value of 1 selects normal speed. Observed examples include 1.0, 0.1, 0.5.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- three seconds in slow motion
CreateThread(function()
    SetTimeScale(0.3)
    Wait(3000)
    SetTimeScale(1.0)
end)
```
