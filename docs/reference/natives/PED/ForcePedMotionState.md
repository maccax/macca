---
name: ForcePedMotionState
kind: native
category: PED
status: experimental
confidence: probable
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

Experimental.

See also: DoesEntityExist, IsEntityAPed
