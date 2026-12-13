---
name: ForcePedDeath
kind: native
category: PED
status: experimental
confidence: probable
---

# ForcePedDeath

Requests the ped’s death with a source ped and weapon identifier.

```lua
ForcePedDeath(ped: Ped, targetPed: Ped, weaponHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Ped attributed as the source of the death.
- `weaponHash` (Hash): Weapon identifier. For a stun query, zero is used without a specific weapon. Observed values include 0x00000000.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
