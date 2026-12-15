# Roadmap

Where nudo is going. How it is built today is in [ARCHITECTURE.md](ARCHITECTURE.md), and the reasons behind each decision are in [docs/adr/](docs/adr/README.md). There are no dates: items are done when they are ready.

## Next

- **Offline writes.** A client keeps its writes in an outbox while the server is out of reach, and sends them when it is back. The client picks the id of a new task, so a create sent twice makes one task ([0001](docs/adr/0001-central-server-with-offline-outbox.md)).
- **Shared projects.** Several users in one instance, with projects they share ([0012](docs/adr/0012-multi-user-within-an-instance.md)).
- **An Android app**, the Flutter client of `nudod` in `app/` ([0069](docs/adr/0069-app-stack.md)).
- **An iOS app**, from the same Flutter client.
- **Push notifications** through a gateway of its own ([0013](docs/adr/0013-push-notifications-through-own-gateway.md)).
- **MCP.** `nudo mcp` could expose the same operations as typed tools for agents.

## Not planned

- Nothing writes to the database except `nudod`. Agents use the `nudo` CLI.
