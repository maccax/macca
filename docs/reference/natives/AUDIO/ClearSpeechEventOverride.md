---
name: ClearSpeechEventOverride
kind: native
category: AUDIO
status: experimental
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

Experimental client call.
