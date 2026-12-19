---
name: UiPromptIsPressed
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptIsPressed

Checks whether the prompt input is held.

```lua
UiPromptIsPressed(prompt: integer): boolean
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

True if the prompt input is held.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UiPromptIsPressed(0))
```

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptSetVisible
