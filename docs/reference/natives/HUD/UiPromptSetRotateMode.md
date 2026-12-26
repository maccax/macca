---
name: UiPromptSetRotateMode
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetRotateMode

Configures a prompt for rotational input.

```lua
UiPromptSetRotateMode(prompt: integer, rotationAmount: number, rotationMode: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `rotationAmount` (number): Rotational progress setting. Its angular unit is not confirmed yet.
- `rotationMode` (integer): Rotation mode or direction selector. Both its symbolic values and direction convention are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetRotateMode(prompt, 1.0, 0)
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetEntity
