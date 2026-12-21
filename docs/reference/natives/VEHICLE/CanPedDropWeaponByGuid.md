---
name: CanPedDropWeaponByGuid
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# CanPedDropWeaponByGuid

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
