---
name: SetPedConfigFlag
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedConfigFlag

Sets a ped configuration bit.

```lua
SetPedConfigFlag(ped: Ped, flagIndex: uint32, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `flagIndex` (uint32): The setting, by its number: [numbers.md](../../numbers.md) says what 282 of them do, for example 527 (no jumping) or 6 (does not go through the windscreen).
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 527: I can no longer jump. 6: I stay in the car when it crashes.
SetPedConfigFlag(PlayerPedId(), 527, true)
SetPedConfigFlag(PlayerPedId(), 6, true)
```

See also: GetPedConfigFlag
