---
name: SetGameTimestampSeconds
kind: native
category: CLOCK
status: stable
confidence: verified
---

# SetGameTimestampSeconds

Replaces the seconds component of a packed timestamp in place. Use seconds 0 through 59.

```lua
SetGameTimestampSeconds(timestamp: integer, seconds: integer): integer
```

## Parameters

- `timestamp` (integer): Packed timestamp in seconds since 1970.
- `seconds` (integer): Seconds from 0 to 59.

## Returns

- `timestamp` (integer): Updated timestamp.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local timestamp = SetGameTimestampSeconds(0, 0)
print(timestamp)
```
