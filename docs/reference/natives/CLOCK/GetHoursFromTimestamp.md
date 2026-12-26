---
name: GetHoursFromTimestamp
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetHoursFromTimestamp

Extracts the hour of day, from 0 through 23, from a nonnegative timestamp in seconds since 1 January 1970.

```lua
GetHoursFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): Nonnegative count of seconds since 1 January 1970.

## Returns

Hour of day, 0 through 23.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetHoursFromTimestamp(0))
```

See also: GetMinutesFromTimestamp
