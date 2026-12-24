---
name: GetGameTimestampDifferenceParts
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetGameTimestampDifferenceParts

Splits the time between the clock of the game and a timestamp into six parts.

```lua
GetGameTimestampDifferenceParts(timestamp: integer): (integer, integer, integer, integer, integer, integer)
```

## Parameters

- `timestamp` (integer): Timestamp compared with the current clock, in seconds.

## Returns

- `seconds` (integer): The seconds.
- `minutes` (integer): The minutes.
- `hours` (integer): The hours.
- `dayOffset` (integer): The days.
- `month` (integer): The months.
- `yearOffset` (integer): The years.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local seconds, minutes, hours, dayOffset, month, yearOffset = GetGameTimestampDifferenceParts(0)
print(seconds, minutes, hours, dayOffset, month, yearOffset)
```

See also: GetGameTimestampParts
