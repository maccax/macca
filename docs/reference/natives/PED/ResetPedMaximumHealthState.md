---
name: ResetPedMaximumHealthState
kind: native
category: PED
status: experimental
confidence: strong
---

# ResetPedMaximumHealthState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Restores the highest allowed health severity to 6.

```lua
ResetPedMaximumHealthState(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetPedMaximumHealthState(PlayerPedId())
```
