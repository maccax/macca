---
name: UiPromptSetType
kind: native
category: HUD
status: experimental
confidence: probable
---

# UiPromptSetType

Enables the selected prompt type by index.

```lua
UiPromptSetType(prompt: integer, typeIndex: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `typeIndex` (integer): Index of the prompt type to enable. The permitted set has not been established.

## Returns

No return value.

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume
