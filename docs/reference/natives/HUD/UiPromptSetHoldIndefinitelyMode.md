---
name: UiPromptSetHoldIndefinitelyMode
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetHoldIndefinitelyMode

Configures a prompt for an indefinite hold.

```lua
UiPromptSetHoldIndefinitelyMode(prompt: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetHoldAutoFillMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode, UiPromptSetMashManualMode
