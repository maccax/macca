---
name: GetItemInteractionCapacity
kind: native
category: OBJECT
status: stable
confidence: strong
---

# GetItemInteractionCapacity

Reads an interaction item's reference capacity, or zero if unavailable.

```lua
GetItemInteractionCapacity(entity: Entity): uint32
```

## Parameters

- `entity` (Entity): Live entity handle.

## Returns

Reads an interaction item's reference capacity, or zero if unavailable.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetItemInteractionCapacity(PlayerPedId()))
```
