---
name: GetHoursFromTimestamp
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetHoursFromTimestamp

Gives the hours of a duration in seconds.

```lua
GetHoursFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): A number of seconds.

## Returns

The hours.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetHoursFromTimestamp(3725))
```
