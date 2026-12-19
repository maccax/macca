---
name: PauseScriptTimer
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# PauseScriptTimer

Pauses a timer. Repeating the call while paused preserves the original pause time.

```lua
PauseScriptTimer(timerId: integer): void
```

## Parameters

- `timerId` (integer): Timer ID in the current context.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
PauseScriptTimer(0)
```
