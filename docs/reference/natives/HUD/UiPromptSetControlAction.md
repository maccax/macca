---
name: UiPromptSetControlAction
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetControlAction

Binds an input action to an interaction prompt.

```lua
UiPromptSetControlAction(prompt: integer, actionHash: Hash): integer
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `actionHash` (Hash): 32-bit identifier of the input action to query or bind.

## Returns

Integer action-binding result. An unresolved prompt returns 4. Other codes are unconfirmed.

## Notes

Client only. Code 4 is returned if the prompt cannot be resolved. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UiPromptSetControlAction(0, actionHash))
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume
