---
name: IsPedBeingStunned
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedBeingStunned

Checks whether the ped is being stunned, optionally filtering by weapon.

```lua
IsPedBeingStunned(ped: Ped, weaponHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `weaponHash` (Hash): Weapon identifier. For a stun query, zero is used without a specific weapon. Observed values include 0x00000000.

## Returns

true if the ped is being stunned, optionally filtering by weapon, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedBeingStunned(PlayerPedId(), 'weaponspec_pistol_service_default'))
```

See also: DoesEntityExist, IsEntityAPed
