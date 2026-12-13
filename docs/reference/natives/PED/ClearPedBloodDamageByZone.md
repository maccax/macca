---
name: ClearPedBloodDamageByZone
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearPedBloodDamageByZone

Clears visible blood damage from a body zone.

```lua
ClearPedBloodDamageByZone(ped: Ped, zoneId: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `zoneId` (integer): Body zone selector for the damage or blood decals. Zone names are unconfirmed.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
