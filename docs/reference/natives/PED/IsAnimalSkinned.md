---
name: IsAnimalSkinned
kind: native
category: PED
status: experimental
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

Client only.

See also: DoesEntityExist, IsEntityAPed
