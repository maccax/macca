---
name: ForcePedMotionState
kind: native
category: PED
status: stable
confidence: strong
---

# ForcePedMotionState

Requests a change to the ped's motion state.

```lua
ForcePedMotionState(ped: Ped, motionHash: Hash, motionMode: integer, motionOption: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `motionHash` (Hash): Identifier of the movement state or asset named by this operation.
- `motionMode` (integer): Movement transition mode selector.
- `motionOption` (boolean): Additional motion switch. The effect of each state is unresolved.

## Returns

Whether the requested change was accepted.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ForcePedMotionState(PlayerPedId(), motionHash, 0, true))
```

See also: DoesEntityExist, IsEntityAPed
