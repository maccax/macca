---
name: BgIsExitflagSet
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# BgIsExitflagSet

Checks whether the current thread has an exit request.

```lua
BgIsExitflagSet(): boolean
```

## Returns

Checks whether the current thread has an exit request.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
BgIsExitflagSet()
```
