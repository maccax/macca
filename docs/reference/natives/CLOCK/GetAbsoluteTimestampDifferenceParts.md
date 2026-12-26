---
name: GetAbsoluteTimestampDifferenceParts
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetAbsoluteTimestampDifferenceParts

Splits the absolute difference between two timestamps using the start of 1970 as the origin. Days and months start at zero.

```lua
GetAbsoluteTimestampDifferenceParts(firstTimestamp: integer, secondTimestamp: integer): (integer, integer, integer, integer, integer, integer)
```

## Parameters

- `firstTimestamp` (integer): First game timestamp in seconds since 1970.
- `secondTimestamp` (integer): Second game timestamp on the same time base.

## Returns

- `secondsOut` (integer): Seconds within the minute.
- `minutesOut` (integer): Minutes within the hour.
- `hoursOut` (integer): Hours within the day.
- `dayOffset` (integer): Zero-based day of the month.
- `monthOut` (integer): Zero-based month.
- `yearOffset` (integer): Number of years since 1970.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local secondsOut, minutesOut, hoursOut, dayOffset, monthOut, yearOffset = GetAbsoluteTimestampDifferenceParts(0, 0)
print(secondsOut, minutesOut, hoursOut, dayOffset, monthOut, yearOffset)
```
