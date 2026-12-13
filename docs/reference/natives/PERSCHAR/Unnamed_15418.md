---
name: Unnamed_15418
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# Unnamed_15418

Checks both parts of the persistent character's owner identity against a context identifier and an 8-bit tag.

```lua
Unnamed_15418(character: Perschar, contextId: uint32, ownerTag: uint32): boolean
```

## Parameters

- `character` (Perschar): Live persistent-character reference.
- `contextId` (uint32): Identifier for the owning context.
- `ownerTag` (uint32): Owner discriminator in the range 0 through 255. Observed literals include 3, 4, 14, 10, 15.

## Returns

Boolean result of the operation.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15418` is a placeholder. An idea? Open an issue.
