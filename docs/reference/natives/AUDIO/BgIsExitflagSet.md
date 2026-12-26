---
name: BgIsExitflagSet
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# BgIsExitflagSet

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
