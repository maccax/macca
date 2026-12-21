---
name: ResetMillisecondsPerGameMinute
kind: native
category: CAM
status: stable
confidence: verified
---

# ResetMillisecondsPerGameMinute

Sets one game minute back to 5,000 milliseconds.

```lua
ResetMillisecondsPerGameMinute(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetMillisecondsPerGameMinute()
```
