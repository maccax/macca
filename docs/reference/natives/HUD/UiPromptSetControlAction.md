---
name: UiPromptSetControlAction
kind: native
category: HUD
status: experimental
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

Code 4 is returned if the prompt cannot be resolved.

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume
