---
name: DoesPedIntimidationTaskHaveFlags
kind: native
category: TASK
status: experimental
confidence: strong
---

# DoesPedIntimidationTaskHaveFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the character's intimidation task has all requested flags. A zero mask tests whether the task exists.

```lua
DoesPedIntimidationTaskHaveFlags(ped: Ped, intimidationFlags: integer): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `intimidationFlags` (integer): Required option mask. Use nonnegative values.

## Returns

Checks whether the character's intimidation task has all requested flags. A zero mask tests whether the task exists.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
DoesPedIntimidationTaskHaveFlags(ped, intimidationFlags)
```
