---
name: SetPedUsingActionMode
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedUsingActionMode

Turns action mode on or off. The last argument is a duration in milliseconds. Use -1 for no time limit.

```lua
SetPedUsingActionMode(ped: Ped, enabled: boolean, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.
- `durationMs` (integer): Duration in milliseconds; -1: no end.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- on the alert until told otherwise
SetPedUsingActionMode(PlayerPedId(), true, -1)
```

See also: DoesEntityExist, IsEntityAPed
