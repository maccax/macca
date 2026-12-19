---
name: UiPromptSetAttribute
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetAttribute

Changes an individual attribute of an interaction prompt.

```lua
UiPromptSetAttribute(prompt: integer, attribute: integer, enabled: boolean): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `attribute` (integer): Prompt attribute index. Values 13 and 21 occur with true. The names of these two flags are unknown. Observed values 13, 21.
- `enabled` (boolean): True enables the named behaviour and false disables it.

## Returns

No return value.

## Notes

Client only. Attribute 0 is the enabled flag. Use a known attribute index. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UiPromptSetAttribute(0, 0, true)
```

See also: UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume, UiPromptSetAllowedAction
