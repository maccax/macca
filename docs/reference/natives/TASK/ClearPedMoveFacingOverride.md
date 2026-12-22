---
name: ClearPedMoveFacingOverride
kind: native
category: TASK
status: stable
confidence: verified
---

# ClearPedMoveFacingOverride

Clears the facing override associated with the ped's movement.

```lua
ClearPedMoveFacingOverride(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the ped faces its way again.

## Example

```lua
ClearPedMoveFacingOverride(PlayerPedId())
```
