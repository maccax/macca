---
name: UiPromptDelete
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptDelete

Deletes a registered or allocated interaction prompt.

```lua
UiPromptDelete(prompt: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UiPromptDelete(0)
```

See also: UiPromptIsValid, UiPromptRegisterBegin, UiPromptRegisterEnd
