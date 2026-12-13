---
name: UiPromptContextSetRadius
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptContextSetRadius

Sets the radius of the prompt's spatial context.

```lua
UiPromptContextSetRadius(prompt: integer, radius: number): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `radius` (number): Sphere or interaction radius in world metres. Use a nonnegative distance.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetVolume, UiPromptSetAllowedAction
