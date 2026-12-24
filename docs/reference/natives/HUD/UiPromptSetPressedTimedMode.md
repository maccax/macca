---
name: UiPromptSetPressedTimedMode
kind: native
category: HUD
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetPressedTimedMode(prompt, 2000)
```

See also: UiPromptSetHoldAutoFillMode, UiPromptSetHoldIndefinitelyMode, UiPromptSetMashAutoFillMode, UiPromptSetMashIndefinitelyMode
