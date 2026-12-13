---
name: ClearPedDamageDecalByZone
kind: native
category: PED
status: experimental
confidence: probable
---

# ClearPedDamageDecalByZone

Clears damage decals selected by body zone and decal identifier.

```lua
ClearPedDamageDecalByZone(ped: Ped, zoneId: integer, decalHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `zoneId` (integer): Body zone selector for the damage or blood decals. Zone names are unconfirmed.
- `decalHash` (Hash): Decal selection key. The complete key list is unconfirmed.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
