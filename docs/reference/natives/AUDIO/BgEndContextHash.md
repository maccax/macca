---
name: BgEndContextHash
kind: native
category: AUDIO
status: stable
confidence: verified
---

# BgEndContextHash

Removes an active background context.

```lua
BgEndContextHash(contextHash: Hash): void
```

## Parameters

- `contextHash` (Hash): Background context hash.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BgEndContextHash(contextHash)
```
