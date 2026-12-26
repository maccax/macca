---
name: TriggerScriptEventWithEmptyPayload
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TriggerScriptEventWithEmptyPayload

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits an event by key with fixed options and a zero-filled 32-byte payload.

```lua
TriggerScriptEventWithEmptyPayload(eventKey: Hash): void
```

## Parameters

- `eventKey` (Hash): Event key to submit.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- eventKey: event key to submit
TriggerScriptEventWithEmptyPayload(eventKey)
```
