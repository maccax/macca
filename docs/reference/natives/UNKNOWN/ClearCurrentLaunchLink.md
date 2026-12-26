---
name: ClearCurrentLaunchLink
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# ClearCurrentLaunchLink

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Releases the current launch link and processes the next one if present.

```lua
ClearCurrentLaunchLink(clearFlag: boolean): void
```

## Parameters

- `clearFlag` (boolean): True also clears the processing indicator.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearCurrentLaunchLink(true)
```
