---
name: Unnamed_15137
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# Unnamed_15137

Writes the absolute time difference as five totals in seconds, minutes, hours, days and 365-day years. The difference uses 32-bit arithmetic.

```lua
Unnamed_15137(firstTimestamp: integer, secondTimestamp: integer, secondsOut: output buffer (4 bytes minimum), minutesOut: output buffer (4 bytes minimum), hoursOut: output buffer (4 bytes minimum), daysOut: output buffer (4 bytes minimum), yearsOut: output buffer (4 bytes minimum)): void
```

## Parameters

- `firstTimestamp` (integer): First timestamp in seconds.
- `secondTimestamp` (integer): Second timestamp in seconds.
- `secondsOut` (output buffer (4 bytes minimum)): Writable output for the total difference in seconds.
- `minutesOut` (output buffer (4 bytes minimum)): Writable output for the total difference in minutes.
- `hoursOut` (output buffer (4 bytes minimum)): Writable output for the total difference in hours.
- `daysOut` (output buffer (4 bytes minimum)): Writable output for the total difference in days.
- `yearsOut` (output buffer (4 bytes minimum)): Writable output for the total difference in 365-day years.

## Returns

No return value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15137` is a placeholder. An idea? Open an issue.
