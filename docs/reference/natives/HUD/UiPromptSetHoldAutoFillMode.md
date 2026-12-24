---
name: UiPromptSetHoldAutoFillMode
kind: native
category: HUD
status: stable
confidence: probable
---

# UiPromptSetHoldAutoFillMode

Configures automatic progress for a hold prompt.

```lua
UiPromptSetHoldAutoFillMode(prompt: integer, autoFillTime: integer, holdTime: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `autoFillTime` (integer): First timing value, likely for automatic filling. Its unit is unknown.
- `holdTime` (integer): Second timing value, likely for holding the control. Its unit is unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetHoldAutoFillMode(prompt, 0, 0)
```

See also: UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode, UiPromptSetMashManualMode
