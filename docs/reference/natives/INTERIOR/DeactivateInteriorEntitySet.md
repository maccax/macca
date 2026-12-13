---
name: DeactivateInteriorEntitySet
kind: native
category: INTERIOR
status: experimental
confidence: probable
---

# DeactivateInteriorEntitySet

Deactivates the specified interior entity set.

```lua
DeactivateInteriorEntitySet(interior: integer, setHash: Hash, updateOption: boolean): void
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.
- `setHash` (Hash): Name key of an entity set defined for this interior.
- `updateOption` (boolean): Boolean forwarded with an interior entity-set change. Its timing effect is unconfirmed. Observed examples include true.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
