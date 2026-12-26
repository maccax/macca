---
name: ClearPedDamageDecalByZone
kind: native
category: PED
status: stable
confidence: probable
---

# ClearPedDamageDecalByZone

Clears damage decals selected by body zone and decal identifier.

```lua
ClearPedDamageDecalByZone(ped: Ped, zoneId: integer, decalHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `zoneId` (integer): Body zone selector for the damage or blood decals. Zone names are not confirmed yet.
- `decalHash` (Hash): Decal selection key. The complete key list is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedDamageDecalByZone(PlayerPedId(), 0, decalHash)
```

See also: DoesEntityExist, IsEntityAPed
