---
name: ScheduleWorldEventEntryDeadline
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ScheduleWorldEventEntryDeadline

Records a deadline for an event entry using the delay from rule 14. A zero secondary key cancels the request.

```lua
ScheduleWorldEventEntryDeadline(eventDelaySpec: bytes[40]): void
```

## Parameters

- `eventDelaySpec` (bytes[40]): Event reference at byte 4, alternate definition key at 20 and nonzero secondary key at 32. Prefer a complete engine descriptor.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ScheduleWorldEventEntryDeadline(eventDelaySpec)
```
