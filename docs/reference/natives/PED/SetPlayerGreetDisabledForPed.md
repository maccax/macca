---
name: SetPlayerGreetDisabledForPed
kind: native
category: PED
status: experimental
confidence: probable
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

Experimental.

See also: DoesEntityExist, IsEntityAPed
