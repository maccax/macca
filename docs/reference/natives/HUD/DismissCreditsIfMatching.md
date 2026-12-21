---
name: DismissCreditsIfMatching
kind: native
category: HUD
status: stable
confidence: strong
---

# DismissCreditsIfMatching

Requests dismissal of the credits on a match and returns whether the key matched.

```lua
DismissCreditsIfMatching(key: integer): boolean
```

## Parameters

- `key` (integer): 32-bit key to compare.

## Returns

Requests dismissal of the credits on a match and returns whether the key matched.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DismissCreditsIfMatching(0))
```
