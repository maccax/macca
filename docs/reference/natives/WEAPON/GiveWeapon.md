---
name: GiveWeapon
kind: native
category: WEAPON
status: requires-vm-setting
confidence: verified
---

# GiveWeapon

Queues a weapon grant on the owning game script.

```lua
GiveWeapon(ped: Ped, weaponData: bytes[48], taskToken: uint32): int64
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `weaponData` (bytes[48]): 48-byte weapon grant descriptor containing the weapon definition.
- `taskToken` (uint32): Token for a weapon-grant task obtained on the owning game script.

## Returns

The queued weapon grant's task ID.

## Notes

Client only. Requires the game script VM setting and an active script VM. Use GiveWeaponToPed for a catalogue weapon. This request returns a task and requires the token issued to its owner. An ammunition count in the observed request does not set the reserve.

## Example

```lua
local function query(ped, weaponData, taskToken)
    return GiveWeapon(ped, weaponData, taskToken)
end
```

See also: GiveWeaponToPed, HasPedGotWeapon, GetPedCurrentHeldWeapon
