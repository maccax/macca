---
name: UiPromptSetTransportMode
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetTransportMode

Selects the transport context used by an interaction prompt.

```lua
UiPromptSetTransportMode(prompt: integer, transportMode: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `transportMode` (integer): Transport context index from 0 through 2. The physical transport categories are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetTransportMode(prompt, 0)
```

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetEntity
