---
name: UiPromptSetEnabled
kind: native
category: HUD
status: experimental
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

Client only.

See also: UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptSetVisible, UiPromptIsJustPressed
