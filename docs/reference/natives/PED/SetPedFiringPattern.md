---
name: SetPedFiringPattern
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedFiringPattern

Assigns a firing pattern to the ped.

```lua
SetPedFiringPattern(ped: Ped, patternHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `patternHash` (Hash): Identifier of a firing-pattern definition. Observed values include 0xAB33510C.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedFiringPattern(PlayerPedId(), patternHash)
```

See also: DoesEntityExist, IsEntityAPed
