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

Client only. Called in game without error on 19/12/2026. A prompt shown in the world (attribute 26) always gives false here, seen in game on 22/12/2026: use IsControlJustPressed(0, action), or UiPromptHasHoldModeCompleted for a hold.

## Example

```lua
print(UiPromptIsJustPressed(0))
```

See also: UiPromptSetEnabled, UiPromptHasHoldModeCompleted, UiPromptIsEnabled, UiPromptSetVisible
