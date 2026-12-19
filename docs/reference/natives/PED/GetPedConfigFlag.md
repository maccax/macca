---
name: GetPedConfigFlag
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedConfigFlag

Reads a configuration bit from either of the ped's two flag banks. An invalid index returns false.

```lua
GetPedConfigFlag(ped: Ped, flagIndex: uint32): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `flagIndex` (uint32): Configuration bit index, 0 through 1115 inclusive. Index 540 controls unlimited stamina. Observed values include 6, 106, 133, 206, 280, 346, 513, 542, 766, 788, 807, 808, 830, 869, 871, 972, 1070, 1096.

## Returns

true if either configuration bank has the bit set. An invalid index or missing ped returns false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedConfigFlag(PlayerPedId(), 0))
```

See also: SetPedConfigFlag
