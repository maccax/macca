---
name: ApplyPedWetnessToAllZones
kind: native
category: PED
status: stable
confidence: verified
---

# ApplyPedWetnessToAllZones

Applies the profile's wetness value to the ped's recognized zones.

```lua
ApplyPedWetnessToAllZones(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Seen in game on 22/12/2026: dark, slicked hair without drops; GetPedWetnessAmount stays 0, DoesPedHaveWetZones becomes true. Not shared with the others.

## Example

```lua
ApplyPedWetnessToAllZones(PlayerPedId())
```
