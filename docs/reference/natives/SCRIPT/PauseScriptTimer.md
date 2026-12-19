---
name: PauseScriptTimer
kind: native
category: SCRIPT
status: experimental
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

Experimental client call.
