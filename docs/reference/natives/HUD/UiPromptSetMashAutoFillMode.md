---
name: UiPromptSetMashAutoFillMode
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptSetMashAutoFillMode

Configures automatic progress for a repeated-press prompt.

```lua
UiPromptSetMashAutoFillMode(prompt: integer, autoFillTimeMs: integer, pressCount: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `autoFillTimeMs` (integer): Time in milliseconds used to compute the automatic rate. Zero disables this rate.
- `pressCount` (integer): Presses needed for full progress. Zero disables the gain.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetMashAutoFillMode(prompt, 0, 0)
```

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashIndefinitelyMode, UiPromptSetMashManualMode
