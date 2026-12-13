---
name: ExplodePedHead
kind: native
category: PED
status: experimental
confidence: strong
---

# ExplodePedHead

Requests a head destruction effect associated with the weapon identifier.

```lua
ExplodePedHead(ped: Ped, weaponHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `weaponHash` (Hash): Weapon identifier. For a stun query, zero is used without a specific weapon.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
