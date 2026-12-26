---
name: GetAbsoluteTimestampDifferenceParts
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# GetAbsoluteTimestampDifferenceParts

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
GetAbsoluteTimestampDifferenceParts(firstTimestamp, secondTimestamp)
```
