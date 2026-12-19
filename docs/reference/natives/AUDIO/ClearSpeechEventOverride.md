---
name: ClearSpeechEventOverride
kind: native
category: AUDIO
status: stable
confidence: verified
---

# ClearSpeechEventOverride

Removes the setting for the given speech event type in the current context.

```lua
ClearSpeechEventOverride(eventType: uint32): void
```

## Parameters

- `eventType` (uint32): Speech event type to remove, from one through ninety-six.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearSpeechEventOverride(0)
```
