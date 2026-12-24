---
name: UiPromptSetType
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptSetType

Enables the selected prompt type by index.

```lua
UiPromptSetType(prompt: integer, typeIndex: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `typeIndex` (integer): Index of the prompt type to enable. The permitted set has not been established.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetType(prompt, 0)
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetEntity
