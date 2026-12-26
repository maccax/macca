---
name: GetBinkScreenIndex
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# GetBinkScreenIndex

Looks up a video screen key and returns its first index from 0 to 7, or -1 for zero or a missing key.

```lua
GetBinkScreenIndex(screen: Hash): integer
```

## Parameters

- `screen` (Hash): Nonzero video screen hash.

## Returns

The first matching screen index (0 to 7), or -1 for a zero or missing key.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetBinkScreenIndex(screen))
```
