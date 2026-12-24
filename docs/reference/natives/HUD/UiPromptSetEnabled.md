---
name: UiPromptSetEnabled
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptSetEnabled

Enables or disables an interaction prompt.

```lua
UiPromptSetEnabled(prompt: integer, enabled: boolean): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `enabled` (boolean): True enables the named behaviour and false disables it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetEnabled(prompt, true)
```

See also: UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptSetVisible, UiPromptIsJustPressed
