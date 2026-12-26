---
name: GetPedFormationPosition
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedFormationPosition

Reads the ped's assigned formation position. May return -1 or -2 depending on failure or formation mode.

```lua
GetPedFormationPosition(group: Entity, ped: Ped): integer
```

## Parameters

- `group` (Entity): Game-issued group handle.
- `ped` (Ped): Current ped handle.

## Returns

The ped's formation position, possibly -1 or -2 depending on failure or formation mode.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- group: the handle of a group, friend: one of its peds
print(GetPedFormationPosition(group, friend))
```
