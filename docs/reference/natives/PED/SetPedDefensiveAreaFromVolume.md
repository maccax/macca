---
name: SetPedDefensiveAreaFromVolume
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedDefensiveAreaFromVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the ped's defensive area from an existing volume and updates behaviour.

```lua
SetPedDefensiveAreaFromVolume(ped: Ped, volumeId: integer, areaOption: boolean, secondary: boolean): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `volumeId` (integer): Live world volume ID.
- `areaOption` (boolean): Option for the selected area, false observed.
- `secondary` (boolean): True selects the secondary variant.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: live world volume ID
SetPedDefensiveAreaFromVolume(PlayerPedId(), volumeId, true, true)
```
