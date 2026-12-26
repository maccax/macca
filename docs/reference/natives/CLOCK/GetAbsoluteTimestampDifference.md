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

- `secondsOut` (integer): Not described yet.
- `minutesOut` (integer): Not described yet.
- `hoursOut` (integer): Not described yet.
- `daysOut` (integer): Not described yet.
- `yearsOut` (integer): Not described yet.

## Notes

Experimental client call.
