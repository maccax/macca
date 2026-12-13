---
name: GetGameTimestampParts
kind: native
category: CLOCK
status: experimental
confidence: guess
---

# GetGameTimestampParts

Decomposes a timestamp into six caller-owned calendar fields. The day is reduced by one and the year by 1970.

```lua
GetGameTimestampParts(timestamp: integer, seconds: script reference, minutes: script reference, hours: script reference, dayOffset: script reference, month: script reference, yearOffset: script reference): void
```

## Parameters

- `timestamp` (integer): Elapsed seconds from the calendar origin, 1 January 1970.
- `seconds` (script reference): Writable 32-bit output for seconds within the minute.
- `minutes` (script reference): Writable 32-bit output for minutes within the hour.
- `hours` (script reference): Writable 32-bit output for the hour of the day.
- `dayOffset` (script reference): Writable 32-bit output for the zero-based day within the month.
- `month` (script reference): Writable 32-bit output for the month, with January equal to zero.
- `yearOffset` (script reference): Writable 32-bit output for the year minus 1970.

## Returns

No return value.

## Notes

A complete Lua binding is unavailable.

See also: Unnamed_15305
