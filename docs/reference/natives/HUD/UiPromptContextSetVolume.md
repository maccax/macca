---
name: UiPromptContextSetVolume
kind: native
category: HUD
status: experimental
confidence: probable
---

# UiPromptContextSetVolume

Associates a world volume with the spatial context of a prompt.

```lua
UiPromptContextSetVolume(prompt: integer, volume: Entity): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `volume` (Entity): Live world volume reference used to delimit the interaction area.

## Returns

No return value.

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptSetAllowedAction
