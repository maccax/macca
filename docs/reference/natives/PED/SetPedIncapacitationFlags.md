---
name: SetPedIncapacitationFlags
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedIncapacitationFlags

Changes the ped's incapacitation flags.

```lua
SetPedIncapacitationFlags(ped: Ped, flags: integer, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `flags` (integer): Bit mask for this operation. The accepted combinations are only partially known.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedIncapacitationFlags(PlayerPedId(), 0, true)
```

See also: DoesEntityExist, IsEntityAPed
