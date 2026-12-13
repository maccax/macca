---
name: SetPedInfiniteAmmoClip
kind: native
category: WEAPON
status: stable
confidence: verified
---

# SetPedInfiniteAmmoClip

Toggles firing without depleting the magazine.

```lua
SetPedInfiniteAmmoClip(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetPedInfiniteAmmoClip(PlayerPedId(), true)
```

See also: SetPedInfiniteAmmo, SetPedInfiniteAmmoAllWeapons
