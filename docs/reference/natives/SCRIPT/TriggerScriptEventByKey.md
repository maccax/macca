---
name: TriggerScriptEventByKey
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TriggerScriptEventByKey

Passes a key and a compact payload to the event handler for the active context.

```lua
TriggerScriptEventByKey(eventKey: Hash, payload: bytes[8]): void
```

## Parameters

- `eventKey` (Hash): Identifier of the event to resolve. 32-bit identifier for the lookup.
- `payload` (bytes[8]): Packed data in one slot, only the first seven bytes are copied.

## Returns

No return value.
