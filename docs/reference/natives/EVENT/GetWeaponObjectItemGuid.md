---
name: GetWeaponObjectItemGuid
kind: native
category: EVENT
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
GetWeaponObjectItemGuid(weaponObject)
```
