---
name: UiPromptSetAttribute
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetAttribute

Sets or removes an attribute of a prompt: among others, the place where it shows.

```lua
UiPromptSetAttribute(prompt: integer, attribute: integer, enabled: boolean): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `attribute` (integer): 0 to 75. 0: enabled; 5: hidden; 26: in the world, instead of the bottom right of the screen; 41 and 68: two other places, where nothing was seen. The scripts of the game also use 13 and 21, whose effect is not known.
- `enabled` (boolean): true sets the attribute, false removes it.

## Returns

No return value.

## Notes

Client only. Seen in game on 21/12/2026: 5 hides the prompt, 26 takes it away from the bottom right; that it then shows in the world was read in the game, not seen yet. The game has six places at most for the prompts of the world, and hides them with their element of the HUD. A number over 75 is refused: 76 made the game crash.

## Example

```lua
local prompt = UiPromptRegisterBegin()
UiPromptSetControlAction(prompt, 'input_context_a')
UiPromptSetLiteralText(prompt, 'Open the hood')
UiPromptSetStandardMode(prompt, 0)
UiPromptContextSetEntity(prompt, car)
UiPromptContextSetRadius(prompt, 4.0)
UiPromptSetAttribute(prompt, 26, true)
UiPromptRegisterEnd(prompt)
UiPromptSetEnabled(prompt, true)
UiPromptSetVisible(prompt, true)
```

See also: UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetEntity, UiPromptSetAllowedAction
