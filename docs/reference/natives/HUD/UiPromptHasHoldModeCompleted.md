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

Client only. Seen in game on 22/12/2026, also for a prompt shown in the world (attribute 26).

## Example

```lua
print(UiPromptHasHoldModeCompleted(0))
```

See also: UiPromptSetEnabled, UiPromptIsEnabled, UiPromptSetVisible, UiPromptIsJustPressed
