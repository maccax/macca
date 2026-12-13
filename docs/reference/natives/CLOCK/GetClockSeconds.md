---
name: GetClockSeconds
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetClockSeconds

Returns the second on the game clock, from 0 to 59.

```lua
GetClockSeconds(): integer
```

## Returns

The second on the game clock, from 0 to 59.

## Notes

Client only.

## Example

```lua
print(GetClockSeconds())
```

See also: GetClockDayOfMonth, GetClockMinutes
