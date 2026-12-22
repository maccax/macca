---
name: SetPedDesiredMoveBlendFromDescriptor
kind: native
category: TASK
status: experimental
confidence: strong
---

# SetPedDesiredMoveBlendFromDescriptor

Updates desired movement from a descriptor. Mode two clamps the value between zero and one.

```lua
SetPedDesiredMoveBlendFromDescriptor(ped: Ped, blendData: int64): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `blendData` (int64): Managed reference containing a float at byte eight, a mode at twelve and an integer at sixteen. At least twenty bytes.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPedDesiredMoveBlendFromDescriptor(ped, blendData)
```
