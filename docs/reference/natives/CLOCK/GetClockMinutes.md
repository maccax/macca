---
name: GetClockMinutes
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetClockMinutes

Returns the minute on the game clock, from 0 to 59.

```lua
GetClockMinutes(): integer
```

## Returns

The minute on the game clock, from 0 to 59.

## Notes

Client only.

## Example

```lua
print(GetClockMinutes())
```

See also: GetClockSeconds, GetClockHours
