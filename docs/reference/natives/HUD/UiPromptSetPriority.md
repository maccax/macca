---
name: UiPromptSetPriority
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetPriority

Selects the priority used to order the prompt.

```lua
UiPromptSetPriority(prompt: integer, priority: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `priority` (integer): Priority index. Indices 0, 1, 2, 3 and 4 select weights -1, 0, 1000, 2000 and 3000 respectively.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume
