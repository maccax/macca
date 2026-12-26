---
name: TriggerScriptEventWithEmptyPayload
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# TriggerScriptEventWithEmptyPayload

Submits an event by key with fixed options and a zero-filled 32-byte payload.

```lua
TriggerScriptEventWithEmptyPayload(eventKey: Hash): void
```

## Parameters

- `eventKey` (Hash): Event key to submit.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TriggerScriptEventWithEmptyPayload(eventKey)
```
