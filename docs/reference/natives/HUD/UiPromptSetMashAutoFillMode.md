---
name: UiPromptSetMashAutoFillMode
kind: native
category: HUD
status: experimental
confidence: probable
---

# UiPromptSetMashAutoFillMode

Configures automatic progress for a repeated-press prompt.

```lua
UiPromptSetMashAutoFillMode(prompt: integer, mashSetting: integer, fillSetting: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `mashSetting` (integer): Timing divisor for automatic decay. Zero selects a zero rate. The rate uses 1000 divided by this value.
- `fillSetting` (integer): Number of presses per unit of progress. The per-press gain is its reciprocal, or zero for a zero argument.

## Returns

No return value.

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashIndefinitelyMode, UiPromptSetMashManualMode
