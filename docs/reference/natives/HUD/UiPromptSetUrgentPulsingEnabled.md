---
name: UiPromptSetUrgentPulsingEnabled
kind: native
category: HUD
status: experimental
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

Client only.

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptSetVisible
