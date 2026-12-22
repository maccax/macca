---
name: GetPedFacingHeading
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedFacingHeading

Reads the facing angle used by the ped heading test in degrees. Returns -1000 for a missing ped.

```lua
GetPedFacingHeading(ped: Ped): number
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Reads the facing angle used by the ped heading test in degrees. Returns -1000 for a missing ped.

## Notes

Client only. Checked in game on 21/12/2026: the same heading as GetEntityHeading when standing still. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A heading goes from 0 to 360: 0 is north, 90 west.

## Example

```lua
print(GetPedFacingHeading(PlayerPedId()))
```
