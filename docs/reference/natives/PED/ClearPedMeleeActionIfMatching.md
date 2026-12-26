---
name: ClearPedMeleeActionIfMatching
kind: native
category: PED
status: stable
confidence: strong
---

# ClearPedMeleeActionIfMatching

Clears the current melee action if its hash matches and returns true on a match.

```lua
ClearPedMeleeActionIfMatching(ped: Ped, actionHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `actionHash` (Hash): Hash of the active melee action.

## Returns

True if the current melee action's hash matches the supplied hash.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ClearPedMeleeActionIfMatching(PlayerPedId(), actionHash))
```
