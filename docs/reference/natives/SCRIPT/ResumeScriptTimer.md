---
name: ResumeScriptTimer
kind: native
category: SCRIPT
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResumeScriptTimer(0)
```
