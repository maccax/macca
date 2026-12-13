---
name: UiPromptSetStandardMode
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetStandardMode

Selects one of the two standard interaction modes.

```lua
UiPromptSetStandardMode(prompt: integer, standardMode: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `standardMode` (integer): Standard behaviour selector. Only 0 and 1 are accepted.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume
