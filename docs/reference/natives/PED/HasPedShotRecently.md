---
name: HasPedShotRecently
kind: native
category: PED
status: stable
confidence: strong
---

# HasPedShotRecently

Checks whether the ped fired during a time window.

```lua
HasPedShotRecently(ped: Ped, timeWindow: number): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `timeWindow` (number): Look-back interval in seconds. The elapsed time must be strictly less than this window.

## Returns

true if the ped fired during a time window, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasPedShotRecently(PlayerPedId(), 1.0))
```

See also: DoesEntityExist, IsEntityAPed
