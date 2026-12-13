---
name: UiPromptSetHoldAutoFillMode
kind: native
category: HUD
status: experimental
confidence: probable
---

# UiPromptSetHoldAutoFillMode

Configures automatic progress for a hold prompt.

```lua
UiPromptSetHoldAutoFillMode(prompt: integer, holdSetting: integer, fillSetting: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `holdSetting` (integer): First nonnegative hold autofill timing setting. Its time base is unconfirmed.
- `fillSetting` (integer): Second nonnegative autofill setting. The exact unit depends on the interaction mode.

## Returns

No return value.

See also: UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode, UiPromptSetMashManualMode
