---
name: SetDriverAggressiveness
kind: native
category: PED
status: stable
confidence: strong
---

# SetDriverAggressiveness

Sets driving aggressiveness for the ped.

```lua
SetDriverAggressiveness(ped: Ped, aggressiveness: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `aggressiveness` (number): Driving aggressiveness from 0 to 1 inclusive. Values outside this range are ignored. Observed values include 1, 0.9, 0.95.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetDriverAggressiveness(PlayerPedId(), 1.0)
```

See also: DoesEntityExist, IsEntityAPed
