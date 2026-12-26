---
name: UiPromptSetMashManualModePressedGrowthSpeed
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetMashManualModePressedGrowthSpeed

Sets the speed of progress growth while the input is pressed in manual mode.

```lua
UiPromptSetMashManualModePressedGrowthSpeed(prompt: integer, growthSpeed: number): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `growthSpeed` (number): Rate of progress growth during a press. The time base is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetMashManualModePressedGrowthSpeed(prompt, 1.0)
```

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
