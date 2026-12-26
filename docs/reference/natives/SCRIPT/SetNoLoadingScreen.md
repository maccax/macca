---
name: SetNoLoadingScreen
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetNoLoadingScreen

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the local loading-screen suppression flag.

```lua
SetNoLoadingScreen(suppressScreen: boolean): void
```

## Parameters

- `suppressScreen` (boolean): True suppresses the loading screen and false clears that setting.

## Returns

No return value.

## Notes

Client only.

See also: GetIsLoadingScreenActive, ShutdownLoadingScreen
