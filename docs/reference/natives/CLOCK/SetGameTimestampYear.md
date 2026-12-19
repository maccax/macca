---
name: SetGameTimestampYear
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# SetGameTimestampYear

Replaces the calendar year in a 32-bit timestamp and writes it back. Supply a full year such as 1970.

```lua
SetGameTimestampYear(timestamp: integer, year: integer = 1970): integer
```

## Parameters

- `timestamp` (integer): Packed timestamp in seconds since 1970.
- `year` (integer): Full calendar year.

## Returns

- `timestamp` (integer): Updated timestamp.

## Notes

Client only.
