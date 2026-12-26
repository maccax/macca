---
name: GetWeaponObjectItemGuid
kind: native
category: EVENT
status: stable
confidence: verified
---

# GetWeaponObjectItemGuid

Copies the weapon object's inventory ID. True means it was copied even if all bytes are zero.

```lua
GetWeaponObjectItemGuid(weaponObject: Entity): (boolean, bytes[16])
```

## Parameters

- `weaponObject` (Entity): Live weapon object.

## Returns

- `result` (boolean): Copies the weapon object's inventory ID. True means it was copied even if all bytes are zero.
- `guidOut` (bytes[16]): Receives the sixteen bytes of the parsed identifier.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, guidOut = GetWeaponObjectItemGuid(GetCurrentPedWeaponEntityIndex(PlayerPedId(), 0))
print(result, guidOut)
```
