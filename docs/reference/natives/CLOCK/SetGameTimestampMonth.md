---
name: SetGameTimestampMonth
kind: native
category: CLOCK
status: stable
confidence: verified
---

# SetGameTimestampMonth

Replaces the month in a 32-bit timestamp and writes it back. January is 0 and December is 11.

```lua
SetGameTimestampMonth(timestamp: integer, month: integer = 0): integer
```

## Parameters

- `timestamp` (integer): Packed timestamp in seconds since 1970.
- `month` (integer): Month from 0 to 11.

## Returns

- `timestamp` (integer): Updated timestamp.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local timestamp = SetGameTimestampMonth(0)
print(timestamp)
```
