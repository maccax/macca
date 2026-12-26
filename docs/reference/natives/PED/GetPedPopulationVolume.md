---
name: GetPedPopulationVolume
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedPopulationVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
