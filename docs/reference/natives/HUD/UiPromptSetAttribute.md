---
name: UiPromptSetAttribute
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetAttribute

Sets or removes an attribute of a prompt.

```lua
UiPromptSetAttribute(prompt: integer, attribute: integer, enabled: boolean): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `attribute` (integer): 0 to 127. 0: enabled; 5: hidden; 26: shown in the world, above its entity or at its point, instead of the bottom right of the screen. The scripts of the game also use 13 and 21, whose effect is not known.
- `enabled` (boolean): true sets the attribute, false removes it.

## Returns

No return value.

## Notes

Client only. Seen in game on 21/12/2026: 26 attaches the button and its text to a vehicle, to the head of a walking character or to a point, and follows it. Set it before or after UiPromptRegisterEnd; false brings the prompt back to the bottom right. Prompts of the same entity stack. For one button, the game shows the nearest prompt only; six places at most are shown at once. A prompt out of its radius, or whose entity is gone, hides by itself; delete it when you are done. 5 hides the prompt. 41, 61, 68 and 76 were tried: nothing useful was seen.

## Example

```lua
-- 'Talk', above the head of this character
local function talkTo(ped)
    local prompt = UiPromptRegisterBegin()
    UiPromptSetControlAction(prompt, 'input_context_a')
    UiPromptSetLiteralText(prompt, 'Talk')
    UiPromptContextSetEntity(prompt, ped)
    UiPromptContextSetPoint(prompt, vector3(0.0, 0.0, 1.1)) -- above the head
    UiPromptContextSetRadius(prompt, 3.0)
    UiPromptSetAttribute(prompt, 26, true)
    UiPromptRegisterEnd(prompt)
    UiPromptSetEnabled(prompt, true)
    UiPromptSetVisible(prompt, true)
    return prompt
end
```

See also: UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetEntity, UiPromptSetAllowedAction
