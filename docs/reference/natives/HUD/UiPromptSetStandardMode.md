---
name: UiPromptSetStandardMode
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetStandardMode

Selects one of the two standard interaction modes.

```lua
UiPromptSetStandardMode(prompt: integer, standardMode: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `standardMode` (integer): Standard behaviour selector. Only 0 and 1 are accepted.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetStandardMode(prompt, 0)
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetEntity
