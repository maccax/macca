---
name: ClearPedMeleeActionIfMatching
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearPedMeleeActionIfMatching

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the current melee action if its hash matches and returns true on a match.

```lua
ClearPedMeleeActionIfMatching(ped: Ped, actionHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `actionHash` (Hash): Hash of the active melee action.

## Returns

Clears the current melee action if its hash matches and returns true on a match.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPedMeleeActionIfMatching(ped, actionHash)
```
