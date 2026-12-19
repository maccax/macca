---
name: SetGameTimestampDayOfMonth
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# SetGameTimestampDayOfMonth

Replaces the day of the month in a 32-bit timestamp and writes it back. Days start at 1.

```lua
SetGameTimestampDayOfMonth(timestamp: integer, dayOfMonth: integer = 1): integer
```

## Parameters

- `timestamp` (integer): Packed timestamp in seconds since 1970.
- `dayOfMonth` (integer): Day of the month starting at 1.

## Returns

- `timestamp` (integer): Updated timestamp.

## Notes

Client only.
