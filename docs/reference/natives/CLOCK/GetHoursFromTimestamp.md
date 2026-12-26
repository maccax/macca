---
name: GetHoursFromTimestamp
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# GetHoursFromTimestamp

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Extracts the hour of day, from 0 through 23, from a nonnegative timestamp in seconds since 1 January 1970.

```lua
GetHoursFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): Nonnegative count of seconds since 1 January 1970.

## Returns

Hour of day, 0 through 23.

## Notes

Experimental client call.

See also: GetMinutesFromTimestamp
