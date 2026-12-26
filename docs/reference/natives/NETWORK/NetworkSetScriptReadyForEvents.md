---
name: NetworkSetScriptReadyForEvents
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkSetScriptReadyForEvents

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
