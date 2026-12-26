---
name: ForcePedDeath
kind: native
category: PED
status: stable
confidence: verified
---

# ForcePedDeath

Requests the ped's death with a source ped and weapon identifier.

```lua
ForcePedDeath(ped: Ped, killerPed: Ped, weaponHash: Hash = 0): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `killerPed` (Ped): Ped credited with the death.
- `weaponHash` (Hash): Name or hash of the weapon; 0: no weapon in particular. Seen in the game: 0x00000000.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'ped' dies, and the player is told as the one who did it
local function kill(ped)
    ForcePedDeath(ped, PlayerPedId())
end
```

See also: DoesEntityExist, IsEntityAPed
