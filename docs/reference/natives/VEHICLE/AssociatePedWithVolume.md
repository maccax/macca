---
name: AssociatePedWithVolume
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# AssociatePedWithVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
AssociatePedWithVolume(volumeId, ped, primary)
```
