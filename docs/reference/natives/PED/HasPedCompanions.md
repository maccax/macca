---
name: HasPedCompanions
kind: native
category: PED
status: stable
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

True if the ped has at least one other linked companion.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasPedCompanions(PlayerPedId()))
```
