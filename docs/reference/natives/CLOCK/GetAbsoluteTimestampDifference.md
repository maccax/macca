---
name: GetAbsoluteTimestampDifference
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# GetAbsoluteTimestampDifference

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
