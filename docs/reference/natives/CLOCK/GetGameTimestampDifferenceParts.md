---
name: GetGameTimestampDifferenceParts
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetGameTimestampDifferenceParts

Decomposes the absolute difference between a current clock value and the input into six outputs.

```lua
GetGameTimestampDifferenceParts(timestamp: integer): (integer, integer, integer, integer, integer, integer)
```

## Parameters

- `timestamp` (integer): Timestamp compared with the current clock, in seconds.

## Returns

- `seconds` (integer): seconds
- `minutes` (integer): minutes
- `hours` (integer): hours
- `dayOffset` (integer): dayOffset
- `month` (integer): month
- `yearOffset` (integer): yearOffset

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local seconds, minutes, hours, dayOffset, month, yearOffset = GetGameTimestampDifferenceParts(0)
print(seconds, minutes, hours, dayOffset, month, yearOffset)
```

See also: GetGameTimestampParts
