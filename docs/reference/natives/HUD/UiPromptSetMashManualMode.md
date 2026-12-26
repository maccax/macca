---
name: UiPromptSetMashManualMode
kind: native
category: HUD
status: stable
confidence: strong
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
- `growthSpeed` (number): Progress growth speed while pressed in manual mode. The time base is not confirmed yet.
- `initialProgress` (number): Initial progress setting copied to the current and initial progress fields. Its range is not confirmed yet.

## Returns

No return value.

## Notes

Client only. The first three settings correspond to the individual gain, decay and pressed-growth controls. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetMashManualMode(prompt, 1.0, 1.0, 1.0, 1.0)
```

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
