---
name: ResetPedMinimumHealthState
kind: native
category: PED
status: experimental
confidence: strong
---

# ResetPedMinimumHealthState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resets the lower bound on allowed ped health states to zero.

```lua
ResetPedMinimumHealthState(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetPedMinimumHealthState(PlayerPedId())
```
