---
name: GetFishingRodReadings
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetFishingRodReadings

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads three numbers of a fishing rod in use, and tells whether the game runs one for that object or that ped.

```lua
GetFishingRodReadings(rodOrPed: Ped): (boolean, bytes[16])
```

## Parameters

- `rodOrPed` (Ped): Fishing rod object or ped holding it.

## Returns

- `result` (boolean): true when the game runs a fishing rod for that object or that ped, otherwise false.
- `readings` (bytes[16]): Three numbers in a row: two measures of the rod, then a difference that is never below zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetFishingRodReadings(rodOrPed)
```
