---
name: IsPedCuffed
kind: native
category: TASK
status: stable
confidence: strong
---

# IsPedCuffed

Checks whether the ped is handcuffed.

```lua
IsPedCuffed(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is handcuffed, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedCuffed(PlayerPedId()))
```
