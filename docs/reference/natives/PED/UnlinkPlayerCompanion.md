---
name: UnlinkPlayerCompanion
kind: native
category: PED
status: stable
confidence: strong
---

# UnlinkPlayerCompanion

Requests removal of a companion link between the player and another ped.

```lua
UnlinkPlayerCompanion(firstPed: Ped, secondPed: Ped, pairOption: boolean, groupOption: boolean): void
```

## Parameters

- `firstPed` (Ped): First ped in the pair.
- `secondPed` (Ped): Second ped in the pair, different from the first.
- `pairOption` (boolean): First link option, both true and false observed.
- `groupOption` (boolean): Second link option, exact effect not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- friend: a ped of your script
UnlinkPlayerCompanion(PlayerPedId(), friend, true, false)
```
