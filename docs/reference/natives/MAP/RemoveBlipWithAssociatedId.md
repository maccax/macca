---
name: RemoveBlipWithAssociatedId
kind: native
category: MAP
status: experimental
confidence: verified
---

# RemoveBlipWithAssociatedId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes a blip and may clear its identifier. Depending on context, also processes a second identifier without clearing it.

```lua
RemoveBlipWithAssociatedId(blipSlot: Entity, associatedId: bytes[8]): void
```

## Parameters

- `blipSlot` (Entity): Blip identifier passed by reference, may be cleared.
- `associatedId` (bytes[8]): Address of the second identifier, read conditionally.

## Returns

No return value.

## Notes

Client only.
