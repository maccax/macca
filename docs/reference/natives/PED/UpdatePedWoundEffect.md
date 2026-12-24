---
name: UpdatePedWoundEffect
kind: native
category: PED
status: stable
confidence: strong
---

# UpdatePedWoundEffect

Updates the ped's wound effect.

```lua
UpdatePedWoundEffect(ped: Ped, intensity: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `intensity` (number): Wound-effect strength from 0 to 1 inclusive. Zero clears the active state.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
UpdatePedWoundEffect(PlayerPedId(), 1.0)
```

See also: SetPedActivateWoundEffect
