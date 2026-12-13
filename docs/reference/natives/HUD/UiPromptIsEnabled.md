---
name: UiPromptIsEnabled
kind: native
category: HUD
status: experimental
confidence: verified
---

# UiPromptIsEnabled

Checks whether an interaction prompt is enabled.

```lua
UiPromptIsEnabled(prompt: integer): boolean
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

True if an interaction prompt is enabled.

## Notes

Client only.

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptSetVisible, UiPromptIsJustPressed
