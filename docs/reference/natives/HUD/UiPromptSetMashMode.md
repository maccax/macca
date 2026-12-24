---
name: UiPromptSetMashMode
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetMashMode

Configures a prompt to complete after a number of presses.

```lua
UiPromptSetMashMode(prompt: integer, pressCount: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `pressCount` (integer): Number of presses required, at least 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
-- Ten presses to finish.
UiPromptSetMashMode(prompt, 10)
```

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
