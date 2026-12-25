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

The rank of this command in the prompt: 0 for the first, 1 for the second. 4: the game refuses this command, or does not know the prompt.

## Notes

Client only. Refused, with 4: 'input_nav_style_horizontal' and 'input_nav_style_vertical'. Two prompts on the same button: only one shows. One prompt with the commands for left and right shows the cross with both arms lit. For a prompt shown in the world (attribute 26), 'input_context_a', '_b', '_x' and '_y' show their button; 'input_context' shows nothing. Seen in game on 22 and 25/12/2026.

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
