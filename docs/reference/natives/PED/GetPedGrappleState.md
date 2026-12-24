---
name: GetPedGrappleState
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedGrappleState

Tells whether a ped is in a hold, on either side.

```lua
GetPedGrappleState(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Above 0 while the ped grabs or is grabbed; 0 or less otherwise.

## Notes

Client only. Seen in game on 23/12/2026 with TaskGrapple. It can be 0 for one frame between two moves: wait half a second at 0 before you say the hold is over. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetPedGrappleState(PlayerPedId()))
```

See also: TaskGrapple, GetPedGrappler, GetPedIsBeingGrappled
