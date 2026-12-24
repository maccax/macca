---
name: PlayFacialAnim
kind: native
category: PED
status: stable
confidence: strong
---

# PlayFacialAnim

Requests a facial animation from the specified dictionary.

```lua
PlayFacialAnim(ped: Ped, animationHash: Hash, dictionaryHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `animationHash` (Hash): Identifier of the facial animation.
- `dictionaryHash` (Hash): Identifier of its animation dictionary.

## Returns

No return value.

## Notes

Client only. Called in a resource's menus on 18/12/2026 without error; its own effect was not checked apart. The expression was not looked at on its own.

## Example

```lua
-- face: a facial clip, of a dictionary loaded with RequestAnimDict
local function express(ped, dict, face)
    PlayFacialAnim(ped, face, dict)
end
```

See also: SetPedCanUseAutoConversationLookat, ClearFacialIdleAnimOverride
