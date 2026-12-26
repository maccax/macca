---
name: GetPedPopulationVolume
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedPopulationVolume

Gets the volume identifier used for population choices for this ped.

```lua
GetPedPopulationVolume(ped: Ped): uint32
```

## Parameters

- `ped` (Ped): Live ped in the world.

## Returns

The ID of the volume used for this ped's population choices.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedPopulationVolume(PlayerPedId()))
```
