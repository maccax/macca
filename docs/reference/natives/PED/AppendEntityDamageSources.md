---
name: AppendEntityDamageSources
kind: native
category: PED
status: stable
confidence: strong
---

# AppendEntityDamageSources

Lists who and what damaged an entity, each once. Older damage can be left out.

```lua
AppendEntityDamageSources(victim: Entity, damageSources: integer, maxAge: uint32): table
```

## Parameters

- `victim` (Entity): Entity whose damage history is checked.
- `damageSources` (integer): 0. The game makes the list itself: you receive it.
- `maxAge` (uint32): Inclusive age limit in game timer units, or zero for all retained history.

## Returns

- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
for _, entity in ipairs(AppendEntityDamageSources(PlayerPedId(), 0, 0)) do print(entity) end
```
