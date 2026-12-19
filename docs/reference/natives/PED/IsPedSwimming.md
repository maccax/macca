---
name: IsPedSwimming
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedSwimming

Checks whether the ped is swimming.

```lua
IsPedSwimming(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is swimming, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedSwimming(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
