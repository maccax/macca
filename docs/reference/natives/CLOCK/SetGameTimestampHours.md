---
name: SetGameTimestampHours
kind: native
category: CLOCK
status: stable
confidence: verified
---

# SetGameTimestampHours

Replaces the hour component of a caller-owned timestamp. Supply an hour from 0 to 23.

```lua
SetGameTimestampHours(timestamp: integer, hour: integer): integer
```

## Parameters

- `timestamp` (integer): Packed timestamp in seconds since 1970.
- `hour` (integer): Hour from 0 to 23.

## Returns

- `timestamp` (integer): Updated timestamp.

## Notes

Client only. Checked in game on 19/12/2026: the hour replaced in the returned date.

## Example

```lua
local timestamp = SetGameTimestampHours(0, 0)
print(timestamp)
```
