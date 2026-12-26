---
name: ClearCurrentLaunchLink
kind: native
category: UNKNOWN
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearCurrentLaunchLink(true)
```
