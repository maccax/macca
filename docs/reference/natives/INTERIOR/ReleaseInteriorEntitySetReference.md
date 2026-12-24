---
name: ReleaseInteriorEntitySetReference
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# ReleaseInteriorEntitySetReference

Updates an interior collection, decrementing the count for a matching entry.

```lua
ReleaseInteriorEntitySetReference(interiorId: integer, setKey: Hash): void
```

## Parameters

- `interiorId` (integer): Valid interior identifier.
- `setKey` (Hash): Key of the interior entity set.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local interior = GetInteriorFromEntity(PlayerPedId())
ReleaseInteriorEntitySetReference(interior, setKey)
```
