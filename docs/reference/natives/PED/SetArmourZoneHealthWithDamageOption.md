---
name: SetArmourZoneHealthWithDamageOption
kind: native
category: PED
status: stable
confidence: strong
---

# SetArmourZoneHealthWithDamageOption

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetArmourZoneHealthWithDamageOption(PlayerPedId(), 1.0, 0, true)
```
