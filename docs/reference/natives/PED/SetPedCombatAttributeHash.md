---
name: SetPedCombatAttributeHash
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedCombatAttributeHash

Applies a combat attribute identified by hash.

```lua
SetPedCombatAttributeHash(ped: Ped, attributeHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `attributeHash` (Hash): Identifier of a combat attribute definition.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
