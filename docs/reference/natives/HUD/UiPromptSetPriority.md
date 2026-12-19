---
name: UiPromptSetPriority
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetPriority

Selects the priority used to order the prompt.

```lua
UiPromptSetPriority(prompt: integer, priority: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `priority` (integer): Priority index. Indices 0, 1, 2, 3 and 4 select weights -1, 0, 1000, 2000 and 3000 respectively.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UiPromptSetPriority(0, 0)
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume
