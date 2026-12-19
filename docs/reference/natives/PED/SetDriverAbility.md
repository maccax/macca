---
name: SetDriverAbility
kind: native
category: PED
status: stable
confidence: strong
---

# SetDriverAbility

Sets the ped's driving ability.

```lua
SetDriverAbility(ped: Ped, ability: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `ability` (number): Driving ability from 0 to 1 inclusive. Out-of-range values are ignored.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetDriverAbility(PlayerPedId(), 1.0)
```

See also: DoesEntityExist, IsEntityAPed
