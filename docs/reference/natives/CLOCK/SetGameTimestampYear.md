---
name: SetGameTimestampYear
kind: native
category: CLOCK
status: stable
confidence: verified
---

# SetGameTimestampYear

Replaces the calendar year in a 32-bit timestamp and writes it back. Supply a full year such as 1970.

```lua
SetGameTimestampYear(timestamp: integer, year: integer = 1970): integer
```

## Parameters

- `timestamp` (integer): Packed timestamp in seconds since 1970.
- `year` (integer): Full calendar year.

## Returns

- `timestamp` (integer): Updated timestamp.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local timestamp = SetGameTimestampYear(0)
print(timestamp)
```
