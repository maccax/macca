# What a resource may do

A resource that runs on your server can do a lot: type any command, read the files of the others, ask the database, send data to a site. That is what you want from the ones you wrote. For one you took somewhere
else, you may want less.

Nothing is limited by default. You decide, resource by resource, in `data/permissions.cfg`.

## Limit one resource

```
add_principal resource.my_garage builtin.limited
```

From now on it only has what you give it:

```
add_ace resource.my_garage access.database allow
add_ace resource.my_garage access.http.api.example.com allow
```

When it asks for something else, the call fails, and the console tells you the exact line to add if you agree. `exec permissions.cfg` applies your changes without a restart; `test_ace resource.my_garage access.database`
answers for one right.

## The rights

| Right | What it opens |
|---|---|
| `access.database` | your database (`Database`). Its own file (`Sqlite`) is always open to it |
| `access.http` | any site. `access.http.api.example.com`: this one only, and an answer that sends it to another site is not followed |
| `access.files` | the files of every resource, to read and write. `access.files.my_shop`: of this one only. Its own files are always open to it |
| `access.resources` | starting and stopping resources, or one: `access.resources.my_shop` |
| `access.convars` | changing the settings of the server, or one: `access.convars.my_setting` |
| `access.players` | removing a player (`DropPlayer`) |
| `command.<name>` | typing this command (`ExecuteCommand`), such as `command.ban`. `command`: all of them. Its own commands are always open to it |

- `add_ace resource.my_garage access allow` gives everything that starts with `access`.
- To take one thing away from a resource that is not limited: `add_ace resource.my_garage access.http deny`. A `deny` always wins.
- For several resources at once, make a group: `add_ace group.from_elsewhere access.database allow`, then `add_principal resource.my_garage group.from_elsewhere`.
- What you say about `builtin.everyone` is about players, not about resources.

## What it does not stop

- **It still talks to your other resources**, through events and exports. If one of them gives money to whoever asks, a limited resource can ask.
- **Its client scripts run on your players' PCs** with the same functions as the others.
- **It can still be slow**, or crash. `resmon` shows what each one costs.

[Signed resources](../scripting/signing.md) tell you who made one, and what changed in it since.
