---
name: UiPromptDelete
kind: native
category: HUD
status: experimental
confidence: verified
---

# UiPromptDelete

Deletes a registered or allocated interaction prompt.

```lua
UiPromptDelete(prompt: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptIsValid, UiPromptRegisterBegin, UiPromptRegisterEnd
