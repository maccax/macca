---
name: GetClockTimeFromDayPhase
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetClockTimeFromDayPhase

Maps a day phase through a piecewise time curve and writes hours, minutes and seconds as separate integers.

```lua
GetClockTimeFromDayPhase(dayPhase: number): (integer, integer, integer)
```

## Parameters

- `dayPhase` (number): Fraction of the day to convert using the time curve.

## Returns

- `hoursOut` (integer): Hour component.
- `minutesOut` (integer): Minute component.
- `secondsOut` (integer): Second component.

## Notes

Client only. Checked in game on 19/12/2026: 0.5 gives 12:31.

## Example

```lua
local hoursOut, minutesOut, secondsOut = GetClockTimeFromDayPhase(1.0)
print(hoursOut, minutesOut, secondsOut)
```
