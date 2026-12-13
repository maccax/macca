---
name: UiPromptSetMashManualModeIncreasePerPress
kind: native
category: HUD
status: experimental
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

Client only.

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
