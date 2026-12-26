---
name: SetPerscharModelName
kind: native
category: PED
status: stable
confidence: verified
---

# SetPerscharModelName

Overrides the persistent character's model and applies it to linked records.

```lua
SetPerscharModelName(characterHash: Hash, pedModel: Model): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.
- `pedModel` (Model): Registered 64-bit character model identifier.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPerscharModelName(characterHash, 'akane')
```
