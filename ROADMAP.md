# Roadmap

Where nudo is going. How it is built today is in [ARCHITECTURE.md](ARCHITECTURE.md), and the reasons behind each decision are in [docs/adr/](docs/adr/README.md). There are no dates: items are done when they are ready.

## Done

- The server (`nudod`), the CLI and the shared types, with automatic backups.
- The terminal UI, with live updates.
- Devices that pair with a single-use code, and a server that runs behind Tailscale Serve or a proxy.
- Docker images and a guide to publish a server.

## Next

- **Offline writes.** A client keeps its writes in an outbox while the server is out of reach, and sends them when it is back. The client picks the id of a new task, so a create sent twice makes one task ([0001](docs/adr/0001-central-server-with-offline-outbox.md)).
- **Shared projects.** Several users in one instance, with projects they share ([0012](docs/adr/0012-multi-user-within-an-instance.md)).
- **Push notifications** through a gateway of its own ([0013](docs/adr/0013-push-notifications-through-own-gateway.md)).
- **An Android app**, the Flutter client of `nudod` in `app/` ([0069](docs/adr/0069-app-stack.md)).
- **An iOS app**, from the same Flutter client.
- **A desktop app** with the same views as the terminal UI, opened with `nudo app`.
- **MCP.** `nudo mcp` could expose the same operations as typed tools for agents.
- **Polish.** A global shortcut for quick capture, and import and export.
- **Homebrew.** A tap, so `brew install` gets the prebuilt `nudo` and `nudod` without Rust, and `brew upgrade` updates them.
- **Windows.** `nudo` and `nudod` run on Windows (its own data and config folders, and a background server that a Ctrl-C in the terminal does not stop), are tested in CI, and ship as prebuilt binaries with an installer.

## Not planned

- Nothing writes to the database except `nudod`. Agents use the `nudo` CLI.
