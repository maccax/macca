---
name: GetSpecialAbilityMeter
kind: native
category: PED
status: experimental
confidence: strong
---

# GetSpecialAbilityMeter

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the special ability meter. The value may be expressed in points.

```lua
GetSpecialAbilityMeter(playerPed: Ped, abilitySlot: integer): number
```

## Parameters

- `playerPed` (Ped): Local player ped.
- `abilitySlot` (integer): Special ability slot, 0 observed.

## Returns

Reads the special ability meter. The value may be expressed in points.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- abilitySlot: special ability slot, 0 observed
print(GetSpecialAbilityMeter(PlayerPedId(), abilitySlot))
```
