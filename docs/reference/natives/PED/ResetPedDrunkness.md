---
name: ResetPedDrunkness
kind: native
category: PED
status: experimental
confidence: strong
---

# ResetPedDrunkness

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Disables drunkenness and resets its intensity to zero.

```lua
ResetPedDrunkness(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetPedDrunkness(PlayerPedId())
```
