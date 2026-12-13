---
name: UiPromptSetPressedTimedMode
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetPressedTimedMode

Selects timed-press mode for an interaction prompt.

```lua
UiPromptSetPressedTimedMode(prompt: integer, durationMs: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `durationMs` (integer): Press duration in milliseconds. Values below 500 are ignored.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
