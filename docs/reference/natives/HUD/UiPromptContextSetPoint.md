---
name: UiPromptContextSetPoint
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptContextSetPoint

Places the prompt's interaction context at a world position.

```lua
UiPromptContextSetPoint(prompt: integer, position: vector3): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `position` (vector3): World position in metres, in x, y, z order.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetAttribute, UiPromptContextSetRadius, UiPromptContextSetVolume, UiPromptSetAllowedAction
