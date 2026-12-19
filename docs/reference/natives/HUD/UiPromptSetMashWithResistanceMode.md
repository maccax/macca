---
name: UiPromptSetMashWithResistanceMode
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetMashWithResistanceMode

Configures a repeated-press prompt with resistance.

```lua
UiPromptSetMashWithResistanceMode(prompt: integer, pressCount: integer, resistance: number, progressFraction: number): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `pressCount` (integer): Number of presses required, at least 1.
- `resistance` (number): Positive coefficient controlling loss relative to progress per press.
- `progressFraction` (number): Progress fraction in the inclusive range 0-1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UiPromptSetMashWithResistanceMode(0, 0, 1.0, 1.0)
```

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
