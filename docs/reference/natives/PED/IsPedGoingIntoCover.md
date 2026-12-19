---
name: IsPedGoingIntoCover
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedGoingIntoCover

Always returns false in this version, even while moving into cover.

```lua
IsPedGoingIntoCover(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Always false on this version.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedGoingIntoCover(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
