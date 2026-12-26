---
name: TaskPerformSequence2
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskPerformSequence2

Requests playback of a selected portion of a recorded sequence.

```lua
TaskPerformSequence2(ped: Ped, sequenceId: integer, startFraction: number, endFraction: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `sequenceId` (integer): ID of a sequence recorded by the script. Use its returned ID.
- `startFraction` (number): First fractional playback setting. The exact mapping to sequence time is not confirmed yet. Seen in the game: 0.1, 0.2, 0.7, 0.8.
- `endFraction` (number): Second fractional playback setting. The exact mapping to sequence time is not confirmed yet. Seen in the game: 0.11, 0.21, 0.71, 0.81.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. Use a sequence owned by the current script. Pairs such as 0.10 and 0.11 occur. Their exact playback interpretation is not confirmed yet. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local sequence = OpenSequenceTask()
-- The orders of the sequence go here, one after the other.
CloseSequenceTask(sequence)
TaskPerformSequence2(PlayerPedId(), sequence, 0.1, 0.7)
```
