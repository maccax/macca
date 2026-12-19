---
name: GetGameTimestampParts
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetGameTimestampParts

Decomposes a timestamp into six caller-owned calendar fields. The day is reduced by one and the year by 1970.

```lua
GetGameTimestampParts(timestamp: integer): (integer, integer, integer, integer, integer, integer)
```

## Parameters

- `timestamp` (integer): Game timestamp to split.

## Returns

- `seconds` (integer): Seconds.
- `minutes` (integer): Minutes.
- `hours` (integer): Hours.
- `dayOffset` (integer): Day of month minus one.
- `month` (integer): Internal month value.
- `yearOffset` (integer): Year minus 1970.

## Notes

Client only. Checked in game on 19/12/2026: one hour, one minute and one second past midnight on 2 January 1970: 1, 1, 1, 1, 0, 0. Days and months count from 0, years from 1970.

## Example

```lua
local seconds, minutes, hours, dayOffset, month, yearOffset = GetGameTimestampParts(0)
print(seconds, minutes, hours, dayOffset, month, yearOffset)
```

See also: GetGameTimestampDifferenceParts
