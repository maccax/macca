---
name: UiPromptRegisterBegin
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptRegisterBegin

Allocates an interaction prompt for configuration before registration.

```lua
UiPromptRegisterBegin(): integer
```

## Returns

Handle of the new prompt. Configure it, finish registration, then delete it after use.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UiPromptRegisterBegin())
```

See also: UiPromptDelete, UiPromptIsValid, UiPromptRegisterEnd
