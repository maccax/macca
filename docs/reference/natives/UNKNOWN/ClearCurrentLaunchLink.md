---
name: ClearCurrentLaunchLink
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# ClearCurrentLaunchLink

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
