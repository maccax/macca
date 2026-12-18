---
name: ClearFocus
kind: native
category: STREAMING
status: stable
confidence: strong
---

# ClearFocus

Clears the script's explicit streaming focus.

```lua
ClearFocus(): void
```

## Returns

No direct return value.

## Notes

Client only. Gives the loading of the world back to the player's surroundings, after SetFocusPosAndVel or SetFocusEntity. Seen in game on 18/12/2026.

## Example

```lua
ClearFocus()
```

See also: SetFocusPosAndVel, SetFocusEntity
