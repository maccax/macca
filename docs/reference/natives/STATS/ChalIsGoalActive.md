---
name: ChalIsGoalActive
kind: native
category: STATS
status: experimental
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

Client only.
