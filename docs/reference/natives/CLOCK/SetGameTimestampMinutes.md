---
name: SetGameTimestampMinutes
kind: native
category: CLOCK
status: stable
confidence: verified
---

# SetGameTimestampMinutes

Replaces the minute component of a caller-owned timestamp. Supply a minute from 0 to 59.

```lua
SetGameTimestampMinutes(timestamp: integer, minute: integer): integer
```

## Parameters

- `timestamp` (integer): Packed timestamp in seconds since 1970.
- `minute` (integer): Minute from 0 to 59.

## Returns

- `timestamp` (integer): Updated timestamp.

## Notes

Client only. Checked in game on 19/12/2026: the minutes replaced in the returned date.

## Example

```lua
local timestamp = SetGameTimestampMinutes(0, 0)
print(timestamp)
```
