---
name: IsHudCounterNonPositive
kind: native
category: HUD
status: stable
confidence: strong
---

# IsHudCounterNonPositive

Returns true when the interface manager's signed count is below one.

```lua
IsHudCounterNonPositive(): boolean
```

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsHudCounterNonPositive())
```
