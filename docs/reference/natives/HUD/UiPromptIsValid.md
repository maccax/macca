---
name: UiPromptIsValid
kind: native
category: HUD
status: experimental
confidence: verified
---

# UiPromptIsValid

Checks whether a prompt handle resolves to a live prompt.

```lua
UiPromptIsValid(prompt: integer): boolean
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

True if a prompt handle resolves to a live prompt.

## Notes

Client only.

See also: UiPromptDelete, UiPromptRegisterBegin, UiPromptRegisterEnd
