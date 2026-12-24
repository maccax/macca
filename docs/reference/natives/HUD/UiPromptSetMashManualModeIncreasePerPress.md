---
name: UiPromptSetMashManualModeIncreasePerPress
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetMashManualModeIncreasePerPress

Sets the progress gained per press in manual repeated-press mode.

```lua
UiPromptSetMashManualModeIncreasePerPress(prompt: integer, increasePerPress: number): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `increasePerPress` (number): Progress gained on each additional press.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetMashManualModeIncreasePerPress(prompt, 1.0)
```

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
