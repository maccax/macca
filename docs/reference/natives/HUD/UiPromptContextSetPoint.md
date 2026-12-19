---
name: UiPromptContextSetPoint
kind: native
category: HUD
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UiPromptContextSetPoint(0, GetEntityCoords(PlayerPedId()))
```

See also: UiPromptSetAttribute, UiPromptContextSetRadius, UiPromptContextSetVolume, UiPromptSetAllowedAction
