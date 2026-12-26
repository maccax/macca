---
name: UiPromptSetMashManualModeDecaySpeed
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetMashManualModeDecaySpeed

Sets how quickly progress decays in manual repeated-press mode.

```lua
UiPromptSetMashManualModeDecaySpeed(prompt: integer, decaySpeed: number): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `decaySpeed` (number): Rate of progress loss. The time base is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetMashManualModeDecaySpeed(prompt, 1.0)
```

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
