---
name: GetPedCauseOfDeath
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedCauseOfDeath

Returns the cause-of-death code recorded for the ped.

```lua
GetPedCauseOfDeath(ped: Ped): uint32
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The cause-of-death code recorded for the ped.

## Notes

Client only. The meanings of all result codes have not been established.

## Example

```lua
print(GetPedCauseOfDeath(PlayerPedId()))
```

See also: GetPedSourceOfDeath, HasEntityBeenDamagedByAnyPed, GetPedTimeOfDeath, GetPedDamageCleanliness
