---
name: SetClockTimeFromDayPhase
kind: native
category: CAM
status: stable
confidence: verified
---

# SetClockTimeFromDayPhase

Sets the clock from a day phase, either directly or by advancing time.

```lua
SetClockTimeFromDayPhase(dayPhase: number, advance: boolean): void
```

## Parameters

- `dayPhase` (number): Day phase to convert, unit not confirmed yet.
- `advance` (boolean): True to advance, false to set directly.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: 0.0 gave 21:45 and 0.75 gave 18:30.

## Example

```lua
SetClockTimeFromDayPhase(1.0, true)
```
