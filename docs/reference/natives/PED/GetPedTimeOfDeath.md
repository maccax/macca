---
name: GetPedTimeOfDeath
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedTimeOfDeath

Returns the timestamp recorded for the ped's death.

```lua
GetPedTimeOfDeath(ped: Ped): uint32
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The timestamp recorded for the ped's death.

## Notes

Client only. The time unit or clock origin for this reading is not confirmed yet.

## Example

```lua
print(GetPedTimeOfDeath(PlayerPedId()))
```

See also: GetPedDamageCleanliness, GetPedCauseOfDeath
