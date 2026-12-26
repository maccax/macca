---
name: ApplyCharacterConfigDefaults
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ApplyCharacterConfigDefaults

Applies a preset set of configuration flags to a live persistent character. Some movement states are also reset.

```lua
ApplyCharacterConfigDefaults(characterHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyCharacterConfigDefaults(characterHash)
```
