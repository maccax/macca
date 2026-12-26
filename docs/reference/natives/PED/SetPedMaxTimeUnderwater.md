---
name: SetPedMaxTimeUnderwater
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedMaxTimeUnderwater

Sets the maximum time the ped can spend underwater.

```lua
SetPedMaxTimeUnderwater(ped: Ped, timeLimit: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `timeLimit` (number): Time limit. Its unit and upper bound are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedMaxTimeUnderwater(PlayerPedId(), 1.0)
```

See also: DoesEntityExist, IsEntityAPed
