---
name: UiPromptSetTransportMode
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptSetTransportMode

Selects the transport context used by an interaction prompt.

```lua
UiPromptSetTransportMode(prompt: integer, transportMode: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `transportMode` (integer): Transport context index from 0 through 2. The physical transport categories are unconfirmed.

## Returns

No return value.

## Notes

Client only.

See also: UiPromptSetAttribute, UiPromptContextSetPoint, UiPromptContextSetRadius, UiPromptContextSetVolume
