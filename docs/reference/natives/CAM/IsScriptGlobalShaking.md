---
name: IsScriptGlobalShaking
kind: native
category: CAM
status: stable
confidence: verified
---

# IsScriptGlobalShaking

Checks whether a global script camera shake is active.

```lua
IsScriptGlobalShaking(): boolean
```

## Returns

Checks whether a global script camera shake is active.

## Notes

Client only. Checked in game on 21/12/2026: true after ShakeScriptGlobal, false after StopScriptGlobalShaking.

## Example

```lua
print(IsScriptGlobalShaking())
```
