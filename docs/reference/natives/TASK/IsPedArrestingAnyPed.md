---
name: IsPedArrestingAnyPed
kind: native
category: TASK
status: stable
confidence: strong
---

# IsPedArrestingAnyPed

Checks whether the ped is arresting another character.

```lua
IsPedArrestingAnyPed(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is arresting another character, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedArrestingAnyPed(PlayerPedId()))
```
