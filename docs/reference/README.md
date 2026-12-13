# Reference

| Folder | What is in it |
|---|---|
| [natives/](natives/) | the natives of the game, by category |
| [functions/](functions/) | the functions of Macca |
| [game-events/](game-events/) | the events of the game (not sent to resources yet) |
| [types.md](types.md) | the types used in signatures |

`status: stable` can be called today; `experimental` cannot yet. `confidence` says how sure we are of the page:
`verified`, `strong`, `probable` or `guess`.

To improve a page: change it and send a pull request, saying how you checked.

## Natives to find

`Unnamed_<number>` is a native whose name is unknown. On a server of your own PC, an experimental or unnamed native can be
tried by its name:

```lua
print(Macca.InvokeNative('Unnamed_13567', ped, Macca.ResultAsInteger()))
```

Found what it does? Open a "game function" issue with your script and what happened. Once checked, it takes its real name,
keeps its number, and its page is renamed.
