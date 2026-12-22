---
name: GetItemInteractionAmount
kind: native
category: OBJECT
status: stable
confidence: strong
---

# GetItemInteractionAmount

Reads the current amount associated with an interaction item, or zero if unavailable.

```lua
GetItemInteractionAmount(entity: Entity): uint32
```

## Parameters

- `entity` (Entity): Live entity handle.

## Returns

Reads the current amount associated with an interaction item, or zero if unavailable.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetItemInteractionAmount(PlayerPedId()))
```
