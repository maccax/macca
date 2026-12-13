---
name: SetTimeScale
kind: native
category: MISC
status: experimental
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

Client only.
