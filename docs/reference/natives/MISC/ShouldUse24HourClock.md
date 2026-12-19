---
name: ShouldUse24HourClock
kind: native
category: MISC
status: stable
confidence: strong
---

# ShouldUse24HourClock

Reports whether the time display uses a 24-hour clock.

```lua
ShouldUse24HourClock(): boolean
```

## Returns

True if the time display uses a 24-hour clock, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ShouldUse24HourClock())
```
