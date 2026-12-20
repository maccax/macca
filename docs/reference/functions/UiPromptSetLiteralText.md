---
name: UiPromptSetLiteralText
kind: function
category: HUD
status: stable
confidence: verified
---

# UiPromptSetLiteralText

Gives a prompt your own text; UiPromptSetText only takes a text of the game.

```lua
UiPromptSetLiteralText(prompt: integer, text: string): boolean
```

## Parameters

- `prompt` (integer): The prompt, from UiPromptRegisterBegin.
- `text` (string): The text of the action.

## Returns

false when the prompt does not exist.

## Notes

Client only. The game shows the key or the button by itself. Seen in game on 20/12/2026.

## Example

```lua
local prompt = UiPromptRegisterBegin()
UiPromptSetControlAction(prompt, 'input_context_a')
UiPromptSetStandardMode(prompt, 0)
UiPromptContextSetPoint(prompt, GetEntityCoords(PlayerPedId()))
UiPromptContextSetRadius(prompt, 2.0)
UiPromptSetLiteralText(prompt, 'Open the garage')
UiPromptRegisterEnd(prompt)
UiPromptSetEnabled(prompt, true)
UiPromptSetVisible(prompt, true)
while not UiPromptIsJustPressed(prompt) do Wait(0) end
UiPromptDelete(prompt)
```

See also: UiPromptRegisterBegin, UiPromptSetText, UiPromptIsJustPressed, UiPromptDelete
