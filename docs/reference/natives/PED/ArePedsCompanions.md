---
name: ArePedsCompanions
kind: native
category: PED
status: stable
confidence: strong
---

# ArePedsCompanions

Checks whether two different peds share a companion link.

```lua
ArePedsCompanions(firstPed: Ped, secondPed: Ped): boolean
```

## Parameters

- `firstPed` (Ped): First ped in the pair.
- `secondPed` (Ped): Second ped in the pair, different from the first.

## Returns

True if the two peds are distinct and linked as companions.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- friend: a ped of your script
print(ArePedsCompanions(PlayerPedId(), friend))
```
