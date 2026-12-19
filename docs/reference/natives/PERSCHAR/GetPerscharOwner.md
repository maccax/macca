---
name: GetPerscharOwner
kind: native
category: PERSCHAR
status: experimental
confidence: verified
---

# GetPerscharOwner

Reads the owner context and tag of a persistent character. With no context, writes zero and 255 and returns false. Tag 254 also yields false.

```lua
GetPerscharOwner(character: Entity): (boolean, uint32, bytes[8])
```

## Parameters

- `character` (Entity): Live persistent-character reference.

## Returns

- `result` (boolean): result
- `contextOut` (uint32): contextOut
- `tagOut` (bytes[8]): tagOut

## Notes

Experimental client call.
