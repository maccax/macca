---
name: DeactivateInteriorEntitySet
kind: native
category: INTERIOR
status: stable
confidence: verified
---

# DeactivateInteriorEntitySet

Deactivates the specified interior entity set.

```lua
DeactivateInteriorEntitySet(interior: integer, setHash: Hash, updateOption: boolean = true): void
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.
- `setHash` (Hash): Name key of an entity set defined for this interior.
- `updateOption` (boolean): Boolean forwarded with an interior entity-set change. Its timing effect is unconfirmed. Observed examples include true.

## Returns

No return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local interior = GetInteriorFromEntity(PlayerPedId())
DeactivateInteriorEntitySet(interior, setHash)
```
