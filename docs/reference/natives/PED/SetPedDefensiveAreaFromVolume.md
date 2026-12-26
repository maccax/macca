---
name: SetPedDefensiveAreaFromVolume
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedDefensiveAreaFromVolume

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedDefensiveAreaFromVolume(PlayerPedId(), 0, true, true)
```
