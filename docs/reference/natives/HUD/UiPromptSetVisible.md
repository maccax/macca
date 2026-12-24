---
name: UiPromptSetVisible
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetVisible

Shows or hides an interaction prompt.

```lua
UiPromptSetVisible(prompt: integer, visible: boolean): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `visible` (boolean): True displays the prompt and false hides it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetVisible(prompt, true)
```

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptIsJustPressed
