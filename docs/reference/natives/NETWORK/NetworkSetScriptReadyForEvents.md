---
name: NetworkSetScriptReadyForEvents
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkSetScriptReadyForEvents

Sets the local ready-for-script-events flag in single-player. It does not start a session.

```lua
NetworkSetScriptReadyForEvents(ready: boolean): void
```

## Parameters

- `ready` (boolean): True marks the script ready for events, false clears the ready flag.

## Returns

No return value.

## Notes

Client only. The local flag changes even without a network session.
