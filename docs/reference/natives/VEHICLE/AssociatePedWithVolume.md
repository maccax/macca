---
name: AssociatePedWithVolume
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# AssociatePedWithVolume

Associates a ped with the volume. Adding a secondary ped requires a primary ped and skips duplicates.

```lua
AssociatePedWithVolume(volumeId: integer, ped: Ped, primary: boolean): void
```

## Parameters

- `volumeId` (integer): Active volume ID.
- `ped` (Ped): Ped to use.
- `primary` (boolean): True replaces the primary ped. False adds a secondary ped.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AssociatePedWithVolume(0, PlayerPedId(), true)
```
