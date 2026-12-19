---
name: SetPedSweat
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedSweat

Overrides visible sweat on the ped. A negative value clears the override.

```lua
SetPedSweat(ped: Ped, sweat: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `sweat` (number): Sweat override level. Negative releases the override. The maximum visible level is unconfirmed. Observed values include -1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedSweat(PlayerPedId(), 1.0)
```

See also: DoesEntityExist, IsEntityAPed
