---
name: UpdatePedWoundEffect
kind: native
category: PED
status: experimental
confidence: probable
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

Experimental.

See also: SetPedActivateWoundEffect
