---
name: IsNightTime
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# IsNightTime

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns true when the current day phase is at most 0.25 or at least 0.75.

```lua
IsNightTime(): boolean
```

## Returns

Returns true when the current day phase is at most 0.25 or at least 0.75.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsNightTime())
```
