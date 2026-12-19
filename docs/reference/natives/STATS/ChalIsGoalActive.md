---
name: ChalIsGoalActive
kind: native
category: STATS
status: stable
confidence: strong
---

# ChalIsGoalActive

Checks whether the selected goal of a challenge is active.

```lua
ChalIsGoalActive(challengeHash: Hash, goalKey: integer): boolean
```

## Parameters

- `challengeHash` (Hash): Key identifying the challenge definition. Observed literals include 0x348D4BE2.
- `goalKey` (integer): 32-bit goal selector within the challenge. An enumeration of valid goals is unavailable.

## Returns

True if the goal exists and is marked active.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ChalIsGoalActive(challengeHash, 0))
```
