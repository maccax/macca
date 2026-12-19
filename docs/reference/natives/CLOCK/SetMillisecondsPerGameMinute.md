---
name: SetMillisecondsPerGameMinute
kind: native
category: CLOCK
status: stable
confidence: strong
---

# SetMillisecondsPerGameMinute

Sets the real-time duration of one game minute in milliseconds. Zero leaves the duration unchanged.

```lua
SetMillisecondsPerGameMinute(milliseconds: integer): void
```

## Parameters

- `milliseconds` (integer): Real milliseconds per in-game minute. Use a positive duration. Zero is ignored.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetMillisecondsPerGameMinute(0)
```

See also: AddToClockTime, SetClockDate, PauseClock, AdvanceClockTimeTo
