---
name: GetPedMaxStamina
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedMaxStamina

Returns the ped's maximum stamina.

```lua
GetPedMaxStamina(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The ped's maximum stamina.

## Notes

Client only. The exact scale and bounds of this reading are not confirmed yet.

## Example

```lua
print(GetPedMaxStamina(PlayerPedId()))
```

See also: GetPedStamina, GetPedHeight
