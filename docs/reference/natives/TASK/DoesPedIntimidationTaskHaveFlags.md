---
name: DoesPedIntimidationTaskHaveFlags
kind: native
category: TASK
status: stable
confidence: strong
---

# DoesPedIntimidationTaskHaveFlags

Checks whether the character's intimidation task has all requested flags. A zero mask tests whether the task exists.

```lua
DoesPedIntimidationTaskHaveFlags(ped: Ped, intimidationFlags: integer): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `intimidationFlags` (integer): Required option mask. Use nonnegative values.

## Returns

True if the intimidation task has all requested flags, with a zero mask requiring only task existence.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesPedIntimidationTaskHaveFlags(PlayerPedId(), 0))
```
