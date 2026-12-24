---
name: ActivateInteriorEntitySet
kind: native
category: INTERIOR
status: stable
confidence: verified
---

# ActivateInteriorEntitySet

Activates an interior entity set with a variant and an update option.

```lua
ActivateInteriorEntitySet(interior: integer, setHash: Hash, variant: integer = 0, updateOption: boolean = true): void
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.
- `setHash` (Hash): Name key of an entity set defined for this interior.
- `variant` (integer): Integer option of the entity-set activation. Its mapping to variants is unconfirmed. Observed examples include 0.
- `updateOption` (boolean): Boolean forwarded with an interior entity-set change. Its timing effect is unconfirmed. Observed examples include true.

## Returns

No return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local interior = GetInteriorFromEntity(PlayerPedId())
ActivateInteriorEntitySet(interior, setHash)
```
