---
name: DoesPedHaveWetZones
kind: native
category: PED
status: stable
confidence: verified
---

# DoesPedHaveWetZones

Checks whether any ped wetness zone has a positive value.

```lua
DoesPedHaveWetZones(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

True if at least one of the ped's wetness zones has a positive value.

## Notes

Client only. Seen in game on 22/12/2026: true in the sea and for 8 to 15 s after leaving it, true after ApplyPedWetnessToAllZones, false after ClearPedWetness. SetPedWetnessAmount does not change it.

## Example

```lua
print(DoesPedHaveWetZones(PlayerPedId()))
```
