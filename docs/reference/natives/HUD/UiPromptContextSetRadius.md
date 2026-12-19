---
name: UiPromptContextSetRadius
kind: native
category: HUD
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UiPromptContextSetRadius(0, 1.0)
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetVolume, UiPromptSetAllowedAction
