---
name: UiPromptRegisterEnd
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptRegisterEnd

Finishes registration of a configured interaction prompt.

```lua
UiPromptRegisterEnd(prompt: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptRegisterEnd(prompt)
```

See also: UiPromptDelete, UiPromptIsValid, UiPromptRegisterBegin
