---
name: GetAbsoluteTimestampDifference
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# GetAbsoluteTimestampDifference

Writes the absolute time difference as five totals in seconds, minutes, hours, days and 365-day years. The difference uses 32-bit arithmetic.

```lua
GetAbsoluteTimestampDifference(firstTimestamp: integer, secondTimestamp: integer): (integer, integer, integer, integer, integer)
```

## Parameters

- `firstTimestamp` (integer): First timestamp in seconds.
- `secondTimestamp` (integer): Second timestamp in seconds.

## Returns

- `secondsOut` (integer): secondsOut
- `minutesOut` (integer): minutesOut
- `hoursOut` (integer): hoursOut
- `daysOut` (integer): daysOut
- `yearsOut` (integer): yearsOut

## Notes

Experimental client call.
