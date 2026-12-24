---
name: UiPromptSetText
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetText

Sets the prompt text from a label key. Zero clears the text.

```lua
UiPromptSetText(prompt: integer, labelHash: Hash): void
```

## Parameters

- `prompt` (integer): ID of the prompt to update.
- `labelHash` (Hash): Text key to display, or zero to clear the text.

## Returns

No return value.

## Notes

Client only. Read in the game's code, not yet seen in game. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetText(prompt, labelHash)
```

See also: UiPromptRegisterBegin, UiPromptSetControlAction, UiPromptRegisterEnd
