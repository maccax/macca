---
name: IsPedIntimidationTaskInMode
kind: native
category: TASK
status: experimental
confidence: verified
---

# IsPedIntimidationTaskInMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the character has an intimidation task in the requested mode.

```lua
IsPedIntimidationTaskInMode(ped: Ped, intimidationMode: integer): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `intimidationMode` (integer): Mode to compare with the active intimidation task.

## Returns

Checks whether the character has an intimidation task in the requested mode.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsPedIntimidationTaskInMode(ped, intimidationMode)
```
