---
name: RemoveAllPedWeapons
kind: function
category: WEAPON
status: stable
confidence: verified
---

# RemoveAllPedWeapons

Takes all the weapons of a ped, in hand or put away. Nothing is left on the ground, and the rounds stay.

```lua
RemoveAllPedWeapons(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped to disarm.

## Returns

No return value.

## Notes

Client only. The weapons the game itself gave the ped go too. Bare hands and tools (the flashlight) stay: a tool goes with RemoveWeaponFromPed. Right after CreatePed too: the weapons of a guard hang on them about a second later, and each one goes then.

## Example

```lua
RemoveAllPedWeapons(PlayerPedId())
RemoveAllPedAmmo(PlayerPedId())
```

See also: RemoveWeaponFromPed, RemoveAllPedAmmo
