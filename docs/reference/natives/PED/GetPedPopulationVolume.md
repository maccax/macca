---
name: GetPedPopulationVolume
kind: native
category: PED
status: experimental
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

Gets the volume identifier used for population choices for this ped.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPedPopulationVolume(PlayerPedId()))
```
