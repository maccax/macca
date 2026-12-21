---
name: RequestCredits
kind: native
category: HUD
status: stable
confidence: strong
---

# RequestCredits

Requests the credits and reports whether its result code is zero.

```lua
RequestCredits(key: integer): boolean
```

## Parameters

- `key` (integer): 32-bit key to compare.

## Returns

Requests the credits and reports whether its result code is zero.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RequestCredits(0))
```
