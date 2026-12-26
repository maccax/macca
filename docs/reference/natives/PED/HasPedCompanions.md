---
name: HasPedCompanions
kind: native
category: PED
status: experimental
confidence: strong
---

# HasPedCompanions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the ped has at least one other linked companion.

```lua
HasPedCompanions(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

Checks whether the ped has at least one other linked companion.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(HasPedCompanions(PlayerPedId()))
```
