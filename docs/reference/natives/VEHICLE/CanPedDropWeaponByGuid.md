---
name: CanPedDropWeaponByGuid
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# CanPedDropWeaponByGuid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the ped can drop this weapon under current equipment restrictions.

```lua
CanPedDropWeaponByGuid(ped: Ped, itemGuid: bytes[16]): boolean
```

## Parameters

- `ped` (Ped): Ped to use.
- `itemGuid` (bytes[16]): 16-byte item identifier.

## Returns

Checks whether the ped can drop this weapon under current equipment restrictions.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CanPedDropWeaponByGuid(ped, itemGuid)
```
