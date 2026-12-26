---
name: GetPedHeight
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedHeight

Returns the ped's height.

```lua
GetPedHeight(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The ped's height.

## Notes

Client only. The exact scale and bounds of this reading are not confirmed yet.

## Example

```lua
print(GetPedHeight(PlayerPedId()))
```

See also: GetPedMaxStamina, IsPedDrunk
