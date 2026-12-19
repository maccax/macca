---
name: HasPedBeenShovedRecently
kind: native
category: PED
status: stable
confidence: strong
---

# HasPedBeenShovedRecently

Checks whether the ped matches the local player's last shove record within the given number of milliseconds, including the limit.

```lua
HasPedBeenShovedRecently(ped: Ped, windowMs: uint32): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `windowMs` (uint32): Look-back interval in milliseconds.

## Returns

true if a shove within a time window is detected, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasPedBeenShovedRecently(PlayerPedId(), 0))
```

See also: DoesEntityExist, IsEntityAPed
