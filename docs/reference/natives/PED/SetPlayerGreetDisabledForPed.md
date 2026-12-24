---
name: SetPlayerGreetDisabledForPed
kind: native
category: PED
status: stable
confidence: strong
---

# SetPlayerGreetDisabledForPed

Disables the player's greeting interaction with the ped.

```lua
SetPlayerGreetDisabledForPed(ped: Ped, player: uint32, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `player` (uint32): Local player index returned by GetPlayerIndex().
- `durationMs` (integer): Duration in milliseconds. Observed values include 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPlayerGreetDisabledForPed(PlayerPedId(), PlayerId(), 0)
```

See also: DoesEntityExist, IsEntityAPed
