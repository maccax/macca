---
name: SetImmediateLawResponseBlocked
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetImmediateLawResponseBlocked

Blocks or unblocks one path for creating immediate law responses. Other conditions still apply.

```lua
SetImmediateLawResponseBlocked(lawBlock: boolean): void
```

## Parameters

- `lawBlock` (boolean): True blocks this creation path. False removes only this restriction.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetImmediateLawResponseBlocked(true)
```
