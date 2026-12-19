---
name: SetPedDesiredLocoMotionType
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedDesiredLocoMotionType(PlayerPedId(), motionHash)
```

See also: DoesEntityExist, IsEntityAPed
