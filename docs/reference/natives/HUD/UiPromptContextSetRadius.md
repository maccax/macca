---
name: UiPromptContextSetRadius
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptContextSetRadius

Sets how close to its point or its entity the player must be for a prompt to show.

```lua
UiPromptContextSetRadius(prompt: integer, radius: number): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `radius` (number): Sphere or interaction radius in world metres. Use a nonnegative distance.

## Returns

No return value.

## Notes

Client only, between UiPromptRegisterBegin and UiPromptRegisterEnd. Seen in game on 21/12/2026: the prompt shows at the bottom right of the screen, whatever its context; the context only says from where it shows, it never places the prompt in the world. UiPromptIsValid and UiPromptIsEnabled stay true out of range.

## Example

```lua
UiPromptContextSetRadius(0, 1.0)
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetEntity, UiPromptSetAllowedAction
