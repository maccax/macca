---
name: GetMonthFromTimestamp
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetMonthFromTimestamp

Returns the zero-based month of a nonnegative timestamp in seconds since 1 January 1970. January is 0 and December is 11.

```lua
GetMonthFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values.

## Returns

Signed 32-bit integer. Returns the zero-based month of a nonnegative timestamp in seconds since 1 January 1970.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetMonthFromTimestamp(0))
```
