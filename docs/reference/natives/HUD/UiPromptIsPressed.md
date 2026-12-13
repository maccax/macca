---
name: UiPromptIsPressed
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptIsPressed

Checks whether the prompt input is held.

```lua
UiPromptIsPressed(prompt: integer): boolean
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

True if the prompt input is held.

## Notes

Client only.

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptSetVisible
