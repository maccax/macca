---
name: Unnamed_13698
kind: native
category: UIEVENTS
status: experimental
confidence: guess
---

# Unnamed_13698

Queues a type-5 message when the supplied script context resolves. The first and last integers are stored separately in the message.

```lua
Unnamed_13698(eventValue: integer, context: input buffer, index: integer): void
```

## Parameters

- `eventValue` (integer): Value stored with the event. Signed 32-bit input. Its valid application range is unresolved.
- `context` (input buffer): Readable script-owned storage. A matching buffer binding is required.
- `index` (integer): Selects an indexed entry. Signed 32-bit input. Its valid application range is unresolved.

## Returns

No return value.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_13698` is a placeholder. An idea? Open an issue.
