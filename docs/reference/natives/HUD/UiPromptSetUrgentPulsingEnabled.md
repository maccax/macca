---
name: UiPromptSetUrgentPulsingEnabled
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetUrgentPulsingEnabled

Enables or disables urgent pulsing on an interaction prompt.

```lua
UiPromptSetUrgentPulsingEnabled(prompt: integer, enabled: boolean): void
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
UiPromptSetUrgentPulsingEnabled(prompt, true)
```

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptSetVisible
