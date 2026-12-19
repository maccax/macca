---
name: SendEntityEventFromDescriptor
kind: native
category: EVENT
status: experimental
confidence: strong
---

# SendEntityEventFromDescriptor

Builds an event descriptor from the entity and a structured payload and submits it to the event dispatcher.

```lua
SendEntityEventFromDescriptor(entity: Entity, descriptor: bytes[48]): void
```

## Parameters

- `entity` (Entity): Entity whose component or state is accessed.
- `descriptor` (bytes[48]): Descriptor of at least 44 bytes with a valid embedded reference.

## Returns

No return value.

## Notes

Client only.
