---
name: GetWeaponObjectComponentHashes
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# GetWeaponObjectComponentHashes

Lists component hashes for a weapon object and reports whether the read succeeded.

```lua
GetWeaponObjectComponentHashes(weaponObject: Entity, keys: int64): (boolean, int64)
```

## Parameters

- `weaponObject` (Entity): Existing weapon object.
- `keys` (int64): Initialized managed list reference. The call may reuse or replace it.

## Returns

- `result` (boolean): Lists component hashes for a weapon object and reports whether the read succeeded.
- `keys` (int64): Initialized managed list reference. The call may reuse or replace it.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetWeaponObjectComponentHashes(weaponObject, keys)
```
