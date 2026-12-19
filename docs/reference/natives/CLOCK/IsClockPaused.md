---
name: IsClockPaused
kind: native
category: CLOCK
status: stable
confidence: verified
---

# IsClockPaused

Returns whether the game clock is paused.

```lua
IsClockPaused(): boolean
```

## Returns

Reads a shared clock-state flag used during pause and time-advance operations.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsClockPaused())
```

See also: PauseClock, AdvanceClockTimeTo
