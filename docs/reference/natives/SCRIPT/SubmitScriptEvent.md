---
name: SubmitScriptEvent
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# SubmitScriptEvent

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a typed game script event. The type descriptor supplies its identifier and payload size.

```lua
SubmitScriptEvent(payload: event payload input, typeInfo: event type object): void
```

## Parameters

- `payload` (event payload input): Prepared event data matching the type descriptor.
- `typeInfo` (event type object): Live game event type object supplying the event kind and payload length.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.
