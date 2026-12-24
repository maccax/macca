---
name: UiPromptContextSetPoint
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptContextSetPoint

Gives the point from which the radius of a prompt is measured.

```lua
UiPromptContextSetPoint(prompt: integer, position: vector3): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `position` (vector3): A place of the world, in metres. After UiPromptContextSetEntity, an offset from the entity.

## Returns

No return value.

## Notes

Client only, between UiPromptRegisterBegin and UiPromptRegisterEnd. Seen in game on 21/12/2026: the context says from where the prompt shows. It appears at the bottom right of the screen, or in the world at this context with attribute 26 of UiPromptSetAttribute. After an entity, a place of the world given here hides the prompt; whether the offset turns with the entity is not known.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptContextSetPoint(prompt, GetEntityCoords(PlayerPedId()))
```

See also: UiPromptSetAttribute, UiPromptContextSetRadius, UiPromptContextSetEntity, UiPromptSetAllowedAction
