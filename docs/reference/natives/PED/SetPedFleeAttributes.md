---
name: SetPedFleeAttributes
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedFleeAttributes

Sets or clears selected flee attributes on the ped.

```lua
SetPedFleeAttributes(ped: Ped, fleeMask: uint32, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `fleeMask` (uint32): Flee attributes to change. Only bits 0-10 are used, so the effective mask is 0-2047. Observed values include 1, 2, 4, 8, 160, 506.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedFleeAttributes(PlayerPedId(), 0, true)
```

See also: IsPedFleeing
