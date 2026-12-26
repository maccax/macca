---
name: ClearPedSweat
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearPedSweat

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resets stored sweat to zero and preserves the override setting.

```lua
ClearPedSweat(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPedSweat(PlayerPedId())
```
