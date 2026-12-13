---
name: SetNoLoadingScreen
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetNoLoadingScreen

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
