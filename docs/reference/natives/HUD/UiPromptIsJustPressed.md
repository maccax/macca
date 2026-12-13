---
name: UiPromptIsJustPressed
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptIsJustPressed

Checks whether a prompt was just pressed on the current frame.

```lua
UiPromptIsJustPressed(prompt: integer): boolean
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

True if a prompt was just pressed on the current frame.

## Notes

Client only.

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptSetVisible
