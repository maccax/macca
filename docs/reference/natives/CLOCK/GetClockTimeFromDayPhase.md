---
name: GetClockTimeFromDayPhase
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# GetClockTimeFromDayPhase

Maps a day phase through a piecewise time curve and writes hours, minutes and seconds as separate integers.

```lua
GetClockTimeFromDayPhase(dayPhase: number, hoursOut: output buffer (4 bytes minimum), minutesOut: output buffer (4 bytes minimum), secondsOut: output buffer (4 bytes minimum)): void
```

## Parameters

- `dayPhase` (number): Input for the day-to-clock conversion curve. Its range is unresolved. Observed literals include 0.25f, 0.75f.
- `hoursOut` (output buffer (4 bytes minimum)): Writable caller-owned hours storage.
- `minutesOut` (output buffer (4 bytes minimum)): Writable caller-owned minutes storage.
- `secondsOut` (output buffer (4 bytes minimum)): Writable caller-owned seconds storage.

## Returns

No return value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
