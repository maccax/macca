---
name: UiPromptSetAllowedAction
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetAllowedAction

Selects the allowed action for a prompt.

```lua
UiPromptSetAllowedAction(prompt: integer, allowedAction: Hash): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `allowedAction` (Hash): Name or 32-bit hash of an allowed action. The list contains 858 identifiers. Examples are 0x7F8D09B8 and 0x098C0832. An unknown name falls back to index 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetAllowedAction(prompt, allowedAction)
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetEntity
