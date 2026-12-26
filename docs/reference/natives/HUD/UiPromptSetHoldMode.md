---
name: UiPromptSetHoldMode
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptSetHoldMode

Configures a prompt to complete after a timed hold.

```lua
UiPromptSetHoldMode(prompt: integer, holdTime: integer): void
```

## Parameters

- `prompt` (integer): Registered prompt ID.
- `holdTime` (integer): Positive hold value, unit not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetHoldMode(prompt, 1000)
```
