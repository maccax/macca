---
name: DecorRegisterLock
kind: native
category: DECORATOR
status: stable
confidence: verified
---

# DecorRegisterLock

Blocks new decorator registrations without removing existing ones.

```lua
DecorRegisterLock(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DecorRegisterLock()
```
