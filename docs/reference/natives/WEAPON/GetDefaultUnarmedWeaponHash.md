---
name: GetDefaultUnarmedWeaponHash
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# GetDefaultUnarmedWeaponHash

Looks up the definition used when this character is unarmed.

```lua
GetDefaultUnarmedWeaponHash(ped: Ped): Hash
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

Default unarmed weapon hash, or 0 if the lookup fails.

## Notes

Client only.

See also: GetPedCurrentHeldWeapon, IsWeaponValid
