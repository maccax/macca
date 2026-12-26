---
name: HasPedTaskCodeContext
kind: native
category: PED
status: stable
confidence: strong
---

# HasPedTaskCodeContext

Checks whether the context used to match ped task codes is active.

```lua
HasPedTaskCodeContext(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

True if the context for matching ped task codes is active.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasPedTaskCodeContext(PlayerPedId()))
```
