---
name: UiPromptSetMashManualModeDecaySpeed
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetMashManualModeDecaySpeed

Sets how quickly progress decays in manual repeated-press mode.

```lua
UiPromptSetMashManualModeDecaySpeed(prompt: integer, decaySpeed: number): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `decaySpeed` (number): Rate of progress loss. The time base is unconfirmed.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
