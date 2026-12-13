---
name: UiPromptHasHoldModeCompleted
kind: native
category: HUD
status: experimental
confidence: verified
---

# UiPromptHasHoldModeCompleted

Checks whether the hold interaction on a prompt has completed.

```lua
UiPromptHasHoldModeCompleted(prompt: integer): boolean
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

True if the hold interaction on a prompt has completed.

## Notes

Client only.

See also: UiPromptSetEnabled, UiPromptIsEnabled, UiPromptSetVisible, UiPromptIsJustPressed
