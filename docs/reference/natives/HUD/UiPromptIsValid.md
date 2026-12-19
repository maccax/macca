---
name: UiPromptIsValid
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptIsValid

Checks whether a prompt handle resolves to a live prompt.

```lua
UiPromptIsValid(prompt: integer): boolean
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.

## Returns

True if a prompt handle resolves to a live prompt.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UiPromptIsValid(0))
```

See also: UiPromptDelete, UiPromptRegisterBegin, UiPromptRegisterEnd
