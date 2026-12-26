---
name: IsPedDowned
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedDowned

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks for health state 3, apparently the downed state.

```lua
IsPedDowned(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

Checks for health state 3, apparently the downed state.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsPedDowned(PlayerPedId()))
```
