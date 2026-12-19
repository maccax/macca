---
name: IsPedVisibilityTracked
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedVisibilityTracked

Checks whether visibility tracking is active for the ped.

```lua
IsPedVisibilityTracked(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if visibility tracking is active for the ped, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedVisibilityTracked(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
