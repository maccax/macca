---
name: ResetPedGestureAnimationOverride
kind: native
category: PED
status: stable
confidence: strong
---

# ResetPedGestureAnimationOverride

Clears the ped's gesture animation override.

```lua
ResetPedGestureAnimationOverride(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPedGestureAnimationOverride(PlayerPedId())
```
