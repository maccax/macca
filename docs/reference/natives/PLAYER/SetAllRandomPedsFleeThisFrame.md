---
name: SetAllRandomPedsFleeThisFrame
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SetAllRandomPedsFleeThisFrame

Requests that ambient peds flee from the player for this frame.

```lua
SetAllRandomPedsFleeThisFrame(playerPed: Ped): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
