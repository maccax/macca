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
- `flagIndex` (uint32): The setting, by its number: [numbers.md](../../numbers.md) says what 282 of them do, for example 527 (no jumping).

## Returns

true if either configuration bank has the bit set. An invalid index or missing ped returns false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 527: can I jump?
print(not GetPedConfigFlag(PlayerPedId(), 527))
```

See also: SetPedConfigFlag
