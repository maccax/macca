---
name: RemovePedFromCurrentGroup
kind: native
category: DRAW
status: stable
confidence: strong
---

# RemovePedFromCurrentGroup

Removes the ped from its current group when linked.

```lua
RemovePedFromCurrentGroup(ped: Ped): void
```

## Parameters

- `ped` (Ped): Handle of an existing ped.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePedFromCurrentGroup(PlayerPedId())
```
