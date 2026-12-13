---
name: GiveWeaponToPed
kind: function
category: WEAPON
status: stable
confidence: verified
---

# GiveWeaponToPed

Queues one catalogue weapon for the ped and returns immediately. Grants are processed in submission order.

```lua
GiveWeaponToPed(ped: Ped, weaponHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `weaponHash` (Hash): Weapon definition name or 32-bit hash from the weapons catalogue.

## Returns

No return value.

## Notes

Client only. Only ped and weaponHash are consumed. Extra ammunition, visibility and equip arguments have no effect. Errors are reported asynchronously.

## Example

```lua
local entry = GetModelCatalog("weapons")[1]
if entry then GiveWeaponToPed(PlayerPedId(), entry.hash) end
```

See also: GetModelCatalog, HasPedGotWeapon, SetCurrentPedWeapon
