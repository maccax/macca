---
name: IsPedCowering
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedCowering

Returns false on this version, including for a valid ped.

```lua
IsPedCowering(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Always false on this version.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedCowering(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
