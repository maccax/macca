---
name: GetPedDrunkness
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedDrunkness

Returns the ped's intoxication level, or zero if the ped is absent.

```lua
GetPedDrunkness(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The ped's intoxication level, or zero if the ped is absent.

## Notes

Client only. The exact scale and bounds of this reading are not confirmed yet.

## Example

```lua
print(GetPedDrunkness(PlayerPedId()))
```

See also: IsPedDrunk, GetPedStamina
