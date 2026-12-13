---
name: UiPromptRegisterEnd
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptRegisterEnd

Finishes registration of a configured interaction prompt.

```lua
UiPromptRegisterEnd(prompt: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptDelete, UiPromptIsValid, UiPromptRegisterBegin
