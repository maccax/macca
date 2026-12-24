---
name: ExplodePedHead
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
ExplodePedHead(PlayerPedId(), 'weaponspec_pistol_service_default')
```

See also: DoesEntityExist, IsEntityAPed
