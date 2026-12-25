---
name: announce
kind: command
where: server console, F8
permission: command.announce
---

# announce

Says something to every player. Macca carries it to the game of each of them, where a resource of your server shows it: it listens to the client event `serverAnnouncement`, like the `macca-example-notices` resource. The console says when nothing shows it. A resource that has its own `announce` command keeps it.

```text
announce <text>
```

## Example

```text
announce The market opens in ten minutes
```
