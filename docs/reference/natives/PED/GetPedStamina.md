---
name: GetPedStamina
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedStamina

Returns the ped's current stamina.

```lua
GetPedStamina(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The ped's current stamina.

## Notes

Client only. The exact scale and bounds of this reading are not confirmed yet.

## Example

```lua
print(GetPedStamina(PlayerPedId()))
```

See also: GetPedDrunkness, GetPedMaxStamina
