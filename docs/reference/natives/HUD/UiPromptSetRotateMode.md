---
name: UiPromptSetRotateMode
kind: native
category: HUD
status: experimental
confidence: probable
---

# UiPromptSetRotateMode

Configures a prompt for rotational input.

```lua
UiPromptSetRotateMode(prompt: integer, rotationAmount: number, rotationMode: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `rotationAmount` (number): Rotational progress setting. Its angular unit is unconfirmed.
- `rotationMode` (integer): Rotation mode or direction selector. Both its symbolic values and direction convention are unconfirmed.

## Returns

No return value.

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume
