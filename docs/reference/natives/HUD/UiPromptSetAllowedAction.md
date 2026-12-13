---
name: UiPromptSetAllowedAction
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetAllowedAction

Selects the allowed action for a prompt.

```lua
UiPromptSetAllowedAction(prompt: integer, allowedAction: Hash): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `allowedAction` (Hash): Name or 32-bit hash of an allowed action. The list contains 858 identifiers. Examples are 0x7F8D09B8 and 0x098C0832. An unknown name falls back to index 0.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume
