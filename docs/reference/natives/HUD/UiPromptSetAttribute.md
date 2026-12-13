---
name: UiPromptSetAttribute
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetAttribute

Changes an individual attribute of an interaction prompt.

```lua
UiPromptSetAttribute(prompt: integer, attribute: integer, enabled: boolean): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `attribute` (integer): Prompt attribute index. Values 13 and 21 occur with true. The names of these two flags are unknown. Observed values 13, 21.
- `enabled` (boolean): True enables the named behaviour and false disables it.

## Returns

No return value.

## Notes

Attribute 0 is the enabled flag. Use a known attribute index.

See also: UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume, UiPromptSetAllowedAction
