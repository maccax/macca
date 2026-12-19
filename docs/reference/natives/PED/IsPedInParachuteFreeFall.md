---
name: IsPedInParachuteFreeFall
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedInParachuteFreeFall

Checks whether the ped is in parachute free fall.

```lua
IsPedInParachuteFreeFall(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is in parachute free fall, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedInParachuteFreeFall(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
