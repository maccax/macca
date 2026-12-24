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
- `flagIndex` (uint32): Configuration bit index, 0 through 1115 inclusive. Index 540 controls unlimited stamina. Observed examples include 3, 4, 6, 7, 12, 14, 15, 38, 39, 57, 86, 88, 90, 91, 98, 106, 113, 115.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 540: this ped never gets tired.
SetPedConfigFlag(PlayerPedId(), 540, true)
```

See also: GetPedConfigFlag
