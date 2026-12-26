---
name: SetArmourZoneHealthWithDamageOption
kind: native
category: PED
status: experimental
confidence: strong
---

# SetArmourZoneHealthWithDamageOption

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets armour for one zone and lets a decrease go through damage processing.

```lua
SetArmourZoneHealthWithDamageOption(ped: Ped, armour: number, zoneIndex: uint32, applyDamage: boolean): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `armour` (number): Requested amount from zero through the zone maximum.
- `zoneIndex` (uint32): Armour zone index from 0 through 5.
- `applyDamage` (boolean): True routes a decrease through damage processing. False requests a direct update.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetArmourZoneHealthWithDamageOption(ped, armour, zoneIndex, applyDamage)
```
