---
name: GetPedFormationPosition
kind: native
category: PED
status: experimental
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

Reads the ped's assigned formation position. May return -1 or -2 depending on failure or formation mode.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetPedFormationPosition(group, ped)
```
