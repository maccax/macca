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
- `weaponHash` (Hash): Name or hash of the weapon; 0: no weapon in particular.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ExplodePedHead(PlayerPedId(), 'weaponspec_pistol_service_default')
```

See also: DoesEntityExist, IsEntityAPed
