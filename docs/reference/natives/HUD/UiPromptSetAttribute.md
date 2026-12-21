---
name: UiPromptSetAttribute
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetAttribute

Sets or removes an attribute of a prompt.

```lua
UiPromptSetAttribute(prompt: integer, attribute: integer, enabled: boolean): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `attribute` (integer): 0 to 25. 0: enabled; 5: hidden. The scripts of the game also use 13 and 21, whose effect is not known.
- `enabled` (boolean): true sets the attribute, false removes it.

## Returns

No return value.

## Notes

Client only. Seen in game on 21/12/2026: 5 hides the prompt; the others change nothing one can see. A number over 25 is refused: 26 moves the prompt from the bottom right to the world, but nothing shows yet, and several of them make the game crash.

## Example

```lua
UiPromptSetAttribute(prompt, 5, true)
```

See also: UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetEntity, UiPromptSetAllowedAction
