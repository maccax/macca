---
name: IsRelationshipAtFullPoints
kind: native
category: PLAYER
status: stable
confidence: verified
---

# IsRelationshipAtFullPoints

Checks whether the relationship has reached one hundred points, regardless of a lower temporary cap.

```lua
IsRelationshipAtFullPoints(): boolean
```

## Returns

Checks whether the relationship has reached one hundred points, regardless of a lower temporary cap.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsRelationshipAtFullPoints())
```
