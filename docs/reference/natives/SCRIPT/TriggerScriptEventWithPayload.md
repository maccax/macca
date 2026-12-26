---
name: TriggerScriptEventWithPayload
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TriggerScriptEventWithPayload

Passes a key and a thirty-two-byte payload under a temporary context on the current thread.

```lua
TriggerScriptEventWithPayload(eventKey: Hash, context: bytes[8], payload: bytes[32]): void
```

## Parameters

- `eventKey` (Hash): Identifier of the event to resolve. 32-bit identifier for the lookup.
- `context` (bytes[8]): Packed context, seven of eight bytes copied.
- `payload` (bytes[32]): Inline 32-byte record. How it is laid out inside is not known yet.

## Returns

No return value.
