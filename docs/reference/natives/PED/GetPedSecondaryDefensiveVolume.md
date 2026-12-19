---
name: GetPedSecondaryDefensiveVolume
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedSecondaryDefensiveVolume

Reads the second volume reference for the selected ped defensive area. Returns zero if missing.

```lua
GetPedSecondaryDefensiveVolume(ped: Ped, alternate: boolean): uint32
```

## Parameters

- `ped` (Ped): Current ped handle.
- `alternate` (boolean): Selects one of the two defensive areas assigned to the ped.

## Returns

Reads an identifier from one of two ped component records. The switch selects the alternate record.

## Notes

Client only. The client has no matching result marker for this type. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedSecondaryDefensiveVolume(PlayerPedId(), true))
```
