---
name: SetAllNeutralRandomPedsFleeThisFrame
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetAllNeutralRandomPedsFleeThisFrame

Requests that neutral ambient peds flee the player this frame.

```lua
SetAllNeutralRandomPedsFleeThisFrame(playerPed: Ped): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
