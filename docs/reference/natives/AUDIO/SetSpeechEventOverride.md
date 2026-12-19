---
name: SetSpeechEventOverride
kind: native
category: AUDIO
status: stable
confidence: verified
---

# SetSpeechEventOverride

Adds or updates a speech event setting in the current context.

```lua
SetSpeechEventOverride(eventType: uint32, value: integer, enabled: boolean): void
```

## Parameters

- `eventType` (uint32): Speech event type from one through ninety-six.
- `value` (integer): Setting for this type, three has been observed.
- `enabled` (boolean): Switch passed to the operation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetSpeechEventOverride(0, 0, true)
```
