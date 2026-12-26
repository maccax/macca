---
name: GetPerscharOwner
kind: native
category: PERSCHAR
status: experimental
confidence: verified
---

# GetPerscharOwner

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the owner context and tag of a persistent character. With no context, writes zero and 255 and returns false. Tag 254 also yields false.

```lua
GetPerscharOwner(character: Entity): (boolean, uint32, bytes[8])
```

## Parameters

- `character` (Entity): Live persistent-character reference.

## Returns

- `result` (boolean): Not described yet.
- `contextOut` (uint32): Not described yet.
- `tagOut` (bytes[8]): Not described yet.

## Notes

Experimental client call.
