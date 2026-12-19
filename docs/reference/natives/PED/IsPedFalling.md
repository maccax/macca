---
name: IsPedFalling
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedFalling

Checks whether the ped is falling.

```lua
IsPedFalling(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is falling, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedFalling(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
