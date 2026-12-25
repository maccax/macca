---
name: TaskItemInteraction
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskItemInteraction

A character takes a real object of the game in the hand and uses it: drinks a can, bites a taco, smokes a cigar, looks at a phone, throws banknotes, reads a book.

```lua
TaskItemInteraction(ped: Ped, interaction: table): boolean
```

## Parameters

- `ped` (Ped): The character: the player, or anyone else.
- `interaction` (table): What they hold, and what they do with it. Its fields are below. Bytes made with string.pack still work.

### The fields of `interaction`

| Field | Type | Without it | Meaning |
|---|---|---|---|
| `move` | name or hash | 0 | The movement to start with (item-moves.md). Without it, give select. |
| `item` | name or hash | 0 | The item of the game it stands for, when it has one. |
| `select` | name or hash | 0 | Lets the game choose the movement for this kind of use; it goes before move. |
| `slot` | name or hash | 0 | Which of the objects of the ped it takes; 0: the first. |
| `model` | name or hash |  | The object in the hand; without it, the one of the movement. |
| `secondModel` | name or hash |  | The second object, for a movement that has two. |
| `blendIn` | number | -1 | Seconds to come into the movement; -1: the game chooses. |
| `duration` | number | -1 | Seconds before it stops on its own; -1: never. |
| `hand` | integer | 0 | 0: the game chooses; 1: the right hand; 2: the left one. When it has no such movement for that hand, it keeps the one it has, without a word. |
| `object` | entity |  | An object that exists already, to take in the hand. |

## Returns

true when the game takes the order; the object comes to the hand half a second later. It does not say that the hand holds something: ask GetItemInteractionEntityFromPed then. false: the game does not know this movement.

## Notes

Client only. The game loads the animations, puts the object in the hand and takes it away at the end: nothing else to do. Start with the movement whose name ends in _base, then go from one to the next with SetItemInteractionState. Leave model out and the game takes its own object: 100 movements tried that way, the right one in the hand each time. held-items.md lists them, and the few that need a model. Seen in game on 25/12/2026: on the player and on others, with a can, a coffee, a taco, a phone, a cigar, banknotes and a book.

## Example

```lua
local me = PlayerPedId()
TaskItemInteraction(me, { move = 'drink_can_male_base' })
Wait(3000)
SetItemInteractionState(me, 'drink_can_male_drink_a') -- a sip, then back to holding it
Wait(5000)
SetItemInteractionState(me, 'drink_can_male_finish')  -- the last one, and the can is thrown away
```

See also: SetItemInteractionState, IsPedRunningTaskItemInteraction, GetItemInteractionEntityFromPed, GetItemInteractionCapacity
