---
name: UiPromptSetStandardizedHoldMode
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetStandardizedHoldMode

Selects a hold preset for a prompt.

```lua
UiPromptSetStandardizedHoldMode(prompt: integer, modeKey: Hash): void
```

## Parameters

- `prompt` (integer): Registered prompt ID.
- `modeKey` (Hash): Nonzero preset hash.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- prompt: the number UiPromptRegisterBegin gave.
UiPromptSetStandardizedHoldMode(prompt, modeKey)
```
