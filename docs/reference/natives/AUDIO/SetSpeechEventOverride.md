---
name: SetSpeechEventOverride
kind: native
category: AUDIO
status: experimental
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

Experimental client call.
