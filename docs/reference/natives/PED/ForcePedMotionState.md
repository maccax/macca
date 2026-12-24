---
name: ForcePedMotionState
kind: native
category: PED
status: stable
confidence: strong
---

# ForcePedMotionState

Puts a ped in a movement state of the game: lying down, crawling, crouched.

```lua
ForcePedMotionState(ped: Ped, motionHash: Hash, motionMode: integer, motionOption: boolean = false): boolean
```

## Parameters

- `ped` (Ped): Ped to act on. Use a live ped handle.
- `motionHash` (Hash): The state to take, by its name: MotionState_Prone_Idle lies down, MotionState_Prone_Walk crawls, MotionState_Crouch_Idle crouches; [values.md](../../values.md) has the 71 of them.
- `motionMode` (integer): Movement transition mode selector. 0 works.
- `motionOption` (boolean): Additional motion switch. false works; what it changes is not known.

## Returns

true, even when the game has no such state: the value proves nothing.

## Notes

Client only. Seen in game on 23/12/2026 on the player: lying down with the game's own movements, the stick then makes them crawl, at 0.43 metres per second. Other names tried (Crawl, Downed, Incapacitated) return true and change nothing. For a wounded pose, up on one elbow, set the "downed" way of moving first (RequestMotionTypeAsset, then SetPedDesiredLocoMotionType): the ped crawls with the stick and reloads on the ground. Aiming brings them back up to a crouch. To keep the player down, disable input_duck, input_jump and input_sprint (DisableControlAction).

## Example

```lua
-- The player lies down; the stick makes them crawl.
ForcePedMotionState(PlayerPedId(), 'MotionState_Prone_Idle', 0, false)
```

See also: SetPedDesiredLocoMotionType, RequestMotionTypeAsset, DisableControlAction
