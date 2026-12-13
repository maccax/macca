---
name: UiPromptSetMashWithResistanceMode
kind: native
category: HUD
status: experimental
confidence: probable
---

# UiPromptSetMashWithResistanceMode

Configures a repeated-press prompt with resistance.

```lua
UiPromptSetMashWithResistanceMode(prompt: integer, pressCount: integer, resistance: number, progressFraction: number): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `pressCount` (integer): Number of presses required, at least 1.
- `resistance` (number): Positive coefficient controlling loss relative to progress per press.
- `progressFraction` (number): Progress fraction in the inclusive range 0 to 1.

## Returns

No return value.

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
