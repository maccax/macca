---
name: GetSecondsFromTimestamp
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetSecondsFromTimestamp

Returns the seconds component, 0 through 59, of a nonnegative timestamp counted in seconds from 1 January 1970.

```lua
GetSecondsFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values.

## Returns

Signed 32-bit integer. Returns the seconds component, 0 through 59, of a nonnegative timestamp counted in seconds from 1 January 1970.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetSecondsFromTimestamp(0))
```
