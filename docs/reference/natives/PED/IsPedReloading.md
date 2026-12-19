---
name: IsPedReloading
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedReloading

Checks whether the ped is reloading.

```lua
IsPedReloading(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is reloading, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedReloading(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
