---
name: ActivateInteriorEntitySet
kind: native
category: INTERIOR
status: experimental
confidence: probable
---

# ActivateInteriorEntitySet

Activates an interior entity set with a variant and an update option.

```lua
ActivateInteriorEntitySet(interior: integer, setHash: Hash, variant: integer, updateOption: boolean): void
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.
- `setHash` (Hash): Name key of an entity set defined for this interior.
- `variant` (integer): Integer option of the entity-set activation. Its mapping to variants is unconfirmed. Observed examples include 0.
- `updateOption` (boolean): Boolean forwarded with an interior entity-set change. Its timing effect is unconfirmed. Observed examples include true.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
