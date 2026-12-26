---
name: AbsolvePedByFaction
kind: native
category: POLICE
status: stable
confidence: strong
---

# AbsolvePedByFaction

Applies a faction pardon to the ped.

```lua
AbsolvePedByFaction(ped: Ped, factionHash: Hash, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `factionHash` (Hash): Faction name or hash. Use "law" for the police.
- `enabled` (boolean): Pardon switch for the faction. Both states are used. Persistence is not confirmed yet.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
AbsolvePedByFaction(PlayerPedId(), "law", true)
```

See also: ClearPlayerWantedLevel, EnableDispatchLaw2
