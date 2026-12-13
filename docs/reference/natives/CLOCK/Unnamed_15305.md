---
name: Unnamed_15305
kind: native
category: CLOCK
status: experimental
confidence: guess
---

# Unnamed_15305

Decomposes the absolute difference between a current clock value and the input into six outputs.

```lua
Unnamed_15305(timestamp: integer, seconds: script reference, minutes: script reference, hours: script reference, dayOffset: script reference, month: script reference, yearOffset: script reference): void
```

## Parameters

- `timestamp` (integer): Timestamp compared with the current clock, in seconds.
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

See also: GetGameTimestampParts

Nobody knows its real name yet: `Unnamed_15305` is a placeholder. An idea? Open an issue.
