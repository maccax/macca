---
name: UiPromptIsEnabled
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptIsEnabled

Checks whether an interaction prompt is enabled.

```lua
UiPromptIsEnabled(prompt: integer): boolean
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

True if an interaction prompt is enabled.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UiPromptIsEnabled(0))
```

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptSetVisible, UiPromptIsJustPressed
