---
name: IsPedClimbing
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedClimbing

Checks whether the ped is climbing.

```lua
IsPedClimbing(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is climbing, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedClimbing(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
