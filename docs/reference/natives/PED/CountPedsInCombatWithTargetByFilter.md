---
name: CountPedsInCombatWithTargetByFilter
kind: native
category: PED
status: stable
confidence: strong
---

# CountPedsInCombatWithTargetByFilter

Counts peds in combat with the target using a filter and flags.

```lua
CountPedsInCombatWithTargetByFilter(ped: Ped, filterKey: integer, flags: uint32): integer
```

## Parameters

- `ped` (Ped): Target whose opponents should be counted.
- `filterKey` (integer): Key required on each opponent. An unknown key yields a count of zero.
- `flags` (uint32): Additional counting flags.

## Returns

Signed 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CountPedsInCombatWithTargetByFilter(PlayerPedId(), 0, 0))
```
