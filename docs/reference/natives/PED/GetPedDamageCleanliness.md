---
name: GetPedDamageCleanliness
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedDamageCleanliness

Returns the damage cleanliness rating recorded for the ped.

```lua
GetPedDamageCleanliness(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The damage cleanliness rating recorded for the ped.

## Notes

Client only. The meanings of all result codes have not been established.

## Example

```lua
print(GetPedDamageCleanliness(PlayerPedId()))
```

See also: GetPedCauseOfDeath, GetPedTimeOfDeath
