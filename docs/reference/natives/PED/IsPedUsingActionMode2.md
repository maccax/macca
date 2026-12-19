---
name: IsPedUsingActionMode2
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedUsingActionMode2

Returns the same action mode state as IsPedUsingActionMode in this version.

```lua
IsPedUsingActionMode2(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the alternative action-mode check is active for this ped.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedUsingActionMode2(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
