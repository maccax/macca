---
name: ClearPedBloodDamageByZone
kind: native
category: PED
status: stable
confidence: strong
---

# ClearPedBloodDamageByZone

Clears visible blood damage from a body zone.

```lua
ClearPedBloodDamageByZone(ped: Ped, zoneId: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `zoneId` (integer): Body zone selector for the damage or blood decals. Zone names are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedBloodDamageByZone(PlayerPedId(), 0)
```

See also: DoesEntityExist, IsEntityAPed
