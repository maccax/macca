---
name: GetMinutesFromTimestamp
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetMinutesFromTimestamp

Extracts the minute of the hour, from 0 through 59, from a nonnegative timestamp in seconds since 1 January 1970.

```lua
GetMinutesFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): Nonnegative count of seconds since 1 January 1970.

## Returns

Minute of the hour, 0 through 59.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetMinutesFromTimestamp(0))
```

See also: GetHoursFromTimestamp
