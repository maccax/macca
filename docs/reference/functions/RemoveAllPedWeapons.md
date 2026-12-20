---
name: RemoveAllPedWeapons
kind: function
category: WEAPON
status: stable
confidence: verified
---

# RemoveAllPedWeapons

Takes every weapon away from a ped.

```lua
RemoveAllPedWeapons(ped: Ped, p1?: boolean): void
```

## Parameters

- `ped` (Ped): The ped.
- `p1` (boolean): Read and ignored.

## Returns

No return value.

## Notes

Client only. Done by the inventory of the game, a moment later. The ammunition stays. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
RemoveAllPedWeapons(PlayerPedId(), true)
```

See also: RemoveWeaponFromPed
