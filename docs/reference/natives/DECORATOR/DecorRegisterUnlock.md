---
name: DecorRegisterUnlock
kind: native
category: DECORATOR
status: stable
confidence: verified
---

# DecorRegisterUnlock

Allows new decorator registrations again.

```lua
DecorRegisterUnlock(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DecorRegisterUnlock()
```
