---
name: HasObjectItemInteractionAmount
kind: native
category: TASK
status: stable
confidence: strong
---

# HasObjectItemInteractionAmount

Checks whether the object has a nonzero interaction amount.

```lua
HasObjectItemInteractionAmount(object: Entity): boolean
```

## Parameters

- `object` (Entity): World object to check.

## Returns

Checks whether the object has a nonzero interaction amount.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasObjectItemInteractionAmount(PlayerPedId()))
```
