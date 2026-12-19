---
name: ResumeScriptTimer
kind: native
category: SCRIPT
status: experimental
confidence: verified
---

# ResumeScriptTimer

Resumes a timer by shifting its start and deadline by the pause duration. A running timer is left unchanged.

```lua
ResumeScriptTimer(timerId: integer): void
```

## Parameters

- `timerId` (integer): ID of the paused timer.

## Returns

No return value.

## Notes

Experimental client call.
