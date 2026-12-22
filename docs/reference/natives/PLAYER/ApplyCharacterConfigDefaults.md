---
name: ApplyCharacterConfigDefaults
kind: native
category: PLAYER
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
ApplyCharacterConfigDefaults(characterHash)
```
