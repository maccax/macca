---
name: HasPedTaskCodeContext
kind: native
category: PED
status: experimental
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

Checks whether the context used to match ped task codes is active.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(HasPedTaskCodeContext(PlayerPedId()))
```
