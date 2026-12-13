---
name: GetClockHours
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetClockHours

Returns the hour on the game clock, from 0 to 23.

```lua
GetClockHours(): integer
```

## Returns

The hour on the game clock, from 0 to 23.

## Notes

Client only.

## Example

```lua
print(GetClockHours())
```

See also: GetClockMinutes, SetClockTime
