---
name: TrySetWorldEventDelay
kind: native
category: EVENT
status: stable
confidence: verified
---

# TrySetWorldEventDelay

Requests a deadline for an identifier by adding the duration to the current timer. A conflicting existing entry can make the request fail. Observed intervals suggest milliseconds.

```lua
TrySetWorldEventDelay(eventId: integer, duration: integer): boolean
```

## Parameters

- `eventId` (integer): Event key to schedule.
- `duration` (integer): Delay added to the timer, likely in milliseconds.

## Returns

Boolean.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(TrySetWorldEventDelay(0, 0))
```
