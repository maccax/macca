---
name: GetItemInteractionFillRatio
kind: native
category: OBJECT
status: stable
confidence: strong
---

# GetItemInteractionFillRatio

Returns the fraction of the interaction item that is full, capped at one. Missing or zero capacity returns zero.

```lua
GetItemInteractionFillRatio(entity: Entity): number
```

## Parameters

- `entity` (Entity): Live entity handle.

## Returns

Returns the fraction of the interaction item that is full, capped at one. Missing or zero capacity returns zero.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetItemInteractionFillRatio(PlayerPedId()))
```
