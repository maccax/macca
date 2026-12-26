---
name: GetPedInfiniteAmmoClip
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetPedInfiniteAmmoClip

Checks whether the ped has an unlimited clip.

```lua
GetPedInfiniteAmmoClip(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Handle of an existing ped.

## Returns

True if the ped's magazine holds unlimited ammunition.

## Notes

Client only. Checked in game on 21/12/2026: true after SetPedInfiniteAmmoClip, false before.

## Example

```lua
print(GetPedInfiniteAmmoClip(PlayerPedId()))
```
