---
name: IsAnimalSkinned
kind: native
category: PED
status: stable
confidence: strong
---

# IsAnimalSkinned

Checks whether the animal has been skinned.

```lua
IsAnimalSkinned(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the animal has been skinned, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAnimalSkinned(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
