---
name: GetSpecialAbilityMeter
kind: native
category: PED
status: stable
confidence: strong
---

# GetSpecialAbilityMeter

Reads the special ability meter. The value may be expressed in points.

```lua
GetSpecialAbilityMeter(playerPed: Ped, abilitySlot: integer): number
```

## Parameters

- `playerPed` (Ped): Local player ped.
- `abilitySlot` (integer): Special ability slot, 0 observed.

## Returns

The current special ability meter reading, possibly in points.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetSpecialAbilityMeter(PlayerPedId(), 0))
```
