---
name: UiPromptContextSetVolume
kind: native
category: HUD
status: stable
confidence: strong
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

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UiPromptContextSetVolume(0, PlayerPedId())
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptSetAllowedAction
