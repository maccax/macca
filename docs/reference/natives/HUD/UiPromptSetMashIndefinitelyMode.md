---
name: UiPromptSetMashIndefinitelyMode
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetMashIndefinitelyMode

Configures a prompt for indefinite repeated presses.

```lua
UiPromptSetMashIndefinitelyMode(prompt: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetMashIndefinitelyMode(prompt)
```

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashManualMode
