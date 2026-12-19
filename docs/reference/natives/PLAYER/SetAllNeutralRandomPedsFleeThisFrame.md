---
name: SetAllNeutralRandomPedsFleeThisFrame
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAllNeutralRandomPedsFleeThisFrame(PlayerPedId())
```

See also: DoesEntityExist, IsEntityAPed
