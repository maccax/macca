---
name: UiPromptSetVisible
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetVisible

Shows or hides an interaction prompt.

```lua
UiPromptSetVisible(prompt: integer, visible: boolean): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `visible` (boolean): True displays the prompt and false hides it.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptIsJustPressed
