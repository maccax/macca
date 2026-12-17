---
name: SetLoadingScreenDone
kind: native
category: SCRIPT
status: stable
confidence: probable
---

# SetLoadingScreenDone

Tells the game that the start is done: it releases the black hold that the game keeps on screen while it loads, so the world shows. The story mode does it itself after placing the player; without it, the resource that spawns the player calls it.

```lua
SetLoadingScreenDone(): void
```

## Returns

No return value.

## Notes

Client only. Call it once, after the player is placed.

## Example

```lua
SetLoadingScreenDone()
ShutdownLoadingScreen()
```

See also: ShutdownLoadingScreen, IsScreenFadedOut
