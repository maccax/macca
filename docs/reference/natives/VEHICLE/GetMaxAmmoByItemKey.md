---
name: GetMaxAmmoByItemKey
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# GetMaxAmmoByItemKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Writes the maximum ammo count for this weapon and ped. An unknown key returns false and leaves the output unchanged.

```lua
GetMaxAmmoByItemKey(ped: Ped, itemKey: integer): (boolean, integer)
```

## Parameters

- `ped` (Ped): Ped to use.
- `itemKey` (integer): Item key of the weapon to check.

## Returns

- `result` (boolean): Writes the maximum ammo count for this weapon and ped. An unknown key returns false and leaves the output unchanged.
- `outMax` (integer): Maximum ammo count written on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetMaxAmmoByItemKey(ped, itemKey)
```
