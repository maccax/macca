---
name: SetItemInteractionState
kind: native
category: TASK
status: stable
confidence: verified
---

# SetItemInteractionState

Goes on to the next movement with the object in the hand: a sip, a bite, a drag, putting it away.

```lua
SetItemInteractionState(ped: Ped, move: Hash, blend: number = 0.25): void
```

## Parameters

- `ped` (Ped): The character who holds an object (TaskItemInteraction).
- `move` (Hash): The next movement, by its name: 'smoke_cigar_drag_a'.
- `blend` (number): Seconds to go from one to the other, 0.25 by default.

## Returns

No return value.

## Notes

Client only. After a sip or a bite, the character goes back to holding the object by themselves. Movements that end in _discard, _finish or _putaway take the object away. Seen in game on 25/12/2026.

## Example

```lua
local me = PlayerPedId()
TaskItemInteraction(me, { move = 'smoke_cigar_base', model = 'prop_am_ped_cigar_01a' })
Wait(3000)
SetItemInteractionState(me, 'smoke_cigar_drag_a')
Wait(6000)
SetItemInteractionState(me, 'smoke_cigar_discard')
```

See also: TaskItemInteraction, GetItemInteractionState
