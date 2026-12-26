---
name: SetSpecialAbilityMeterWithOptions
kind: native
category: PED
status: experimental
confidence: probable
---

# SetSpecialAbilityMeterWithOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets a special ability meter to a fraction of its capacity with two calculation options.

```lua
SetSpecialAbilityMeterWithOptions(playerPed: Ped, abilitySlot: integer, meterFraction: number, alternate: boolean, useBase: boolean): void
```

## Parameters

- `playerPed` (Ped): Local player ped.
- `abilitySlot` (integer): Special ability slot, 0 observed.
- `meterFraction` (number): Fraction clamped to 0-1.
- `alternate` (boolean): Meter update option, false observed.
- `useBase` (boolean): True uses base capacity even if a positive alternative exists.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- abilitySlot: special ability slot, 0 observed
SetSpecialAbilityMeterWithOptions(PlayerPedId(), abilitySlot, 1.0, true, true)
```
