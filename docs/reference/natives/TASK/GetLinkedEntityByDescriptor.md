---
name: GetLinkedEntityByDescriptor
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetLinkedEntityByDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds an entity linked to a supported object using a descriptor. Returns a null handle if lookup fails.

```lua
GetLinkedEntityByDescriptor(linkOwner: Entity, memberLookup: bytes[24]): Entity
```

## Parameters

- `linkOwner` (Entity): Entity whose links are being queried or changed.
- `memberLookup` (bytes[24]): Lookup data read through byte 22. Keep the type and identifiers together.

## Returns

Finds an entity linked to a supported object using a descriptor. Returns a null handle if lookup fails.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetLinkedEntityByDescriptor(linkOwner, memberLookup)
```
