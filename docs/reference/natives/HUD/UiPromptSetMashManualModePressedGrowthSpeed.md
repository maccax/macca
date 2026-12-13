---
name: UiPromptSetMashManualModePressedGrowthSpeed
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetMashManualModePressedGrowthSpeed

Sets the speed of progress growth while the input is pressed in manual mode.

```lua
UiPromptSetMashManualModePressedGrowthSpeed(prompt: integer, growthSpeed: number): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `growthSpeed` (number): Rate of progress growth during a press. The time base is unconfirmed.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
