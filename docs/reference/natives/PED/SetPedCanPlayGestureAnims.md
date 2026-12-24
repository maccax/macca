---
name: SetPedCanPlayGestureAnims
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCanPlayGestureAnims

Controls gesture animations on the ped.

```lua
SetPedCanPlayGestureAnims(ped: Ped, enabled: boolean, gestureSlot: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.
- `gestureSlot` (integer): Gesture animation slot, 1 through 6 inclusive. The effect associated with each slot remains unconfirmed. Observed values include 1, 2.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCanPlayGestureAnims(PlayerPedId(), false, 1)
```

See also: DoesEntityExist, IsEntityAPed
