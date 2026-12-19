---
name: IsPedStopped
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedStopped

Checks whether the ped has stopped moving.

```lua
IsPedStopped(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped has stopped moving, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedStopped(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
