---
name: UiPromptSetMashManualMode
kind: native
category: HUD
status: experimental
confidence: probable
---

# UiPromptSetMashManualMode

Configures four progress settings for manual repeated presses.

```lua
UiPromptSetMashManualMode(prompt: integer, increasePerPress: number, decaySpeed: number, growthSpeed: number, initialProgress: number): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `increasePerPress` (number): Manual progress setting stored as the per-press gain coefficient.
- `decaySpeed` (number): Manual progress decay coefficient. Its sign is inverted internally.
- `growthSpeed` (number): Progress growth speed while pressed in manual mode. The time base is unconfirmed.
- `initialProgress` (number): Initial progress setting copied to the current and initial progress fields. Its range is unconfirmed.

## Returns

No return value.

## Notes

The first three settings correspond to the individual gain, decay and pressed-growth controls.

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
