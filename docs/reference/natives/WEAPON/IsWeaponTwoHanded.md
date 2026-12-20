---
name: IsWeaponTwoHanded
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsWeaponTwoHanded

Checks whether a weapon is classified for two-handed use.

```lua
IsWeaponTwoHanded(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true when both two-handed classification bits match.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponTwoHanded('weaponspec_pistol_service_default'))
```

See also: IsWeaponOneHanded
