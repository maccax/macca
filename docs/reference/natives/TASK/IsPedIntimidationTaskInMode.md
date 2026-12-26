---
name: IsPedIntimidationTaskInMode
kind: native
category: TASK
status: stable
confidence: verified
---

# IsPedIntimidationTaskInMode

Checks whether the character has an intimidation task in the requested mode.

```lua
IsPedIntimidationTaskInMode(ped: Ped, intimidationMode: integer): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `intimidationMode` (integer): Mode to compare with the active intimidation task.

## Returns

True if the character has an intimidation task in the requested mode.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedIntimidationTaskInMode(PlayerPedId(), 0))
```
