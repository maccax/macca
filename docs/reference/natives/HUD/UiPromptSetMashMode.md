---
name: UiPromptSetMashMode
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetMashMode

Configures a prompt to complete after a number of presses.

```lua
UiPromptSetMashMode(prompt: integer, pressCount: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `pressCount` (integer): Number of presses required, at least 1.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
