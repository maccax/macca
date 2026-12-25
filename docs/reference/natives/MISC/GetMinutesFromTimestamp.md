---
name: GetMinutesFromTimestamp
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetMinutesFromTimestamp

Gives the minutes of a duration in seconds.

```lua
GetMinutesFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): A number of seconds.

## Returns

The minutes.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetMinutesFromTimestamp(3725))
```
