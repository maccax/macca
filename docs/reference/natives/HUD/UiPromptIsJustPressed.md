---
name: UiPromptIsJustPressed
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptIsJustPressed

Checks whether a prompt was just pressed on the current frame.

```lua
UiPromptIsJustPressed(prompt: integer): boolean
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

True if a prompt was just pressed on the current frame.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UiPromptIsJustPressed(0))
```

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptSetVisible
