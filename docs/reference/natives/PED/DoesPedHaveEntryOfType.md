---
name: DoesPedHaveEntryOfType
kind: native
category: PED
status: stable
confidence: verified
---

# DoesPedHaveEntryOfType

Checks up to six entries associated with the ped for a matching type.

```lua
DoesPedHaveEntryOfType(ped: Ped, linkedType: integer): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `linkedType` (integer): Type code to match exactly.

## Returns

Checks up to six entries associated with the ped for a matching type.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesPedHaveEntryOfType(PlayerPedId(), 0))
```
