---
name: DoesPlayerVehHaveRadio
kind: native
category: AUDIO
status: stable
confidence: strong
---

# DoesPlayerVehHaveRadio

Reports whether the player's current vehicle has radio support.

```lua
DoesPlayerVehHaveRadio(): boolean
```

## Returns

True if the player's current vehicle has radio support, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesPlayerVehHaveRadio())
```
