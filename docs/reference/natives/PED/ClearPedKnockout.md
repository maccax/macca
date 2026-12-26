---
name: ClearPedKnockout
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearPedKnockout

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests recovery from a knockout. Full health is not guaranteed.

```lua
ClearPedKnockout(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPedKnockout(PlayerPedId())
```
