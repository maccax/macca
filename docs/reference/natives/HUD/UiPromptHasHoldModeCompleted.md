---
name: UiPromptHasHoldModeCompleted
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptHasHoldModeCompleted

Checks whether the hold interaction on a prompt has completed.

```lua
UiPromptHasHoldModeCompleted(prompt: integer): boolean
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

True if the hold interaction on a prompt has completed.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UiPromptHasHoldModeCompleted(0))
```

See also: UiPromptSetEnabled, UiPromptIsEnabled, UiPromptSetVisible, UiPromptIsJustPressed
