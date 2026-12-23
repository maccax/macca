---
name: GetWeaponObjectComponentHashes
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetWeaponObjectComponentHashes

Lists the pieces the held weapon has now.

```lua
GetWeaponObjectComponentHashes(weaponObject: Entity): (boolean, Hash[])
```

## Parameters

- `weaponObject` (Entity): The weapon held: GetCurrentPedWeaponEntityIndex(ped, 0).

## Returns

- `found` (boolean): false without a weapon.
- `components` (Hash[]): The hashes of its pieces.

## Notes

Client only. Seen in game on 23/12/2026.

## Example

```lua
local found, pieces = GetWeaponObjectComponentHashes(GetCurrentPedWeaponEntityIndex(PlayerPedId(), 0))
if found then print(#pieces) end
```

See also: HasWeaponGotWeaponComponent, GiveWeaponComponentsToWeaponObject, GetCurrentPedWeaponEntityIndex
