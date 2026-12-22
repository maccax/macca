---
name: GetPedFallDamageScale
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedFallDamageScale

Reads the fall damage scale capped by the shared setting. Returns zero without a ped.

```lua
GetPedFallDamageScale(ped: Ped): number
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Reads the fall damage scale capped by the shared setting. Returns zero without a ped.

## Notes

Client only. Checked in game on 21/12/2026: 15 at first, then the scale set by SetPedFallDamageScale.

## Example

```lua
print(GetPedFallDamageScale(PlayerPedId()))
```
