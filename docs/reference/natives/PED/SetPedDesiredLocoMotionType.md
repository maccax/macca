---
name: SetPedDesiredLocoMotionType
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedDesiredLocoMotionType

Requests a desired locomotion type for the ped.

```lua
SetPedDesiredLocoMotionType(ped: Ped, motionHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `motionHash` (Hash): Identifier of the movement state or asset named by this operation.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
