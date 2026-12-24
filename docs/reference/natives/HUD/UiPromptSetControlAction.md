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

Client only. Code 4 is returned if the prompt cannot be resolved. For a prompt shown in the world (attribute 26), 'input_context_a', '_b', '_x' and '_y' show their button; 'input_context' shows nothing (seen in game on 22/12/2026).

## Example

```lua
-- 'Repair', next to the car the player just left
local function repairPrompt(car)
    local prompt = UiPromptRegisterBegin()
    UiPromptSetControlAction(prompt, 'input_context_a')
    UiPromptSetLiteralText(prompt, 'Repair')
    UiPromptContextSetEntity(prompt, car)
    UiPromptContextSetRadius(prompt, 2.5)
    UiPromptRegisterEnd(prompt)
    UiPromptSetEnabled(prompt, true)
    UiPromptSetVisible(prompt, true)
    return prompt
end
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetEntity
