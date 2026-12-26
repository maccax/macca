---
name: GetBinkScreenIndex
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetBinkScreenIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a video screen key and returns its first index from 0 to 7, or -1 for zero or a missing key.

```lua
GetBinkScreenIndex(screen: Hash): integer
```

## Parameters

- `screen` (Hash): Nonzero video screen hash.

## Returns

Looks up a video screen key and returns its first index from 0 to 7, or -1 for zero or a missing key.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- screen: nonzero video screen hash
print(GetBinkScreenIndex(screen))
```
