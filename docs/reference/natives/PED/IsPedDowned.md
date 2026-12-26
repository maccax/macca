---
name: IsPedDowned
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedDowned

Checks for health state 3, apparently the downed state.

```lua
IsPedDowned(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

True if the ped's health state is 3, apparently indicating a downed ped.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedDowned(PlayerPedId()))
```
