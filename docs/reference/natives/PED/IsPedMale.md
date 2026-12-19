---
name: IsPedMale
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedMale

Checks whether the game classifies the ped as male.

```lua
IsPedMale(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the game classifies the ped as male, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedMale(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
