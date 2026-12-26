---
name: RequestCurrentScreenFade
kind: native
category: LAW
status: stable
confidence: verified
---

# RequestCurrentScreenFade

Registers a fade request for the current context with empty settings. The fade direction is not confirmed yet.

```lua
RequestCurrentScreenFade(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestCurrentScreenFade()
```
