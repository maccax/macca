---
name: HasPedCompanions
kind: native
category: PED
status: experimental
confidence: strong
---

# HasPedCompanions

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
