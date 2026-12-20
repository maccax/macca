---
name: UiPromptSetLiteralText
kind: function
category: HUD
status: stable
confidence: strong
---

# UiPromptSetLiteralText

Gives any text to a prompt of the game.

```lua
UiPromptSetLiteralText(prompt: integer, text: string): boolean
```

## Parameters

- `prompt` (integer): The prompt.
- `text` (string): Any text.

## Returns

false when the prompt no longer exists.

## Notes

Client only. UiPromptSetText only takes a label of the game. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
UiPromptSetLiteralText(prompt, 'Open the garage')
```

See also: UiPromptSetText
