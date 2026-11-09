# 0013. Push notifications through our own gateway

- Status: Accepted
- Date: 2026-10-20

## Context

**Push notifications in the mobile apps (multi-user):** alerts when someone shares a task with you or sends you a reminder. They need the multi-user design of [0012](0012-multi-user-within-an-instance.md).

## Decision

- **Scope:** the multi-user setup within an instance described in [0012](0012-multi-user-within-an-instance.md). Sharing between different instances would be federation and stays out; if it ever becomes necessary, it will be decided separately.
- **Own push gateway**, hosted by me, as Matrix (Sygnal), Nextcloud and Bitwarden do. The APNs (`.p8`) and FCM credentials belong to whoever publishes the apps and cannot go inside each self-hosted `nudod`. The flow:
  1. The app registers with APNs/FCM and sends its token to the `nudod` where it has an account.
  2. `nudod` stores the tokens (`device_tokens`: token, user, platform, date) and, when there is an event, makes a `POST` to the gateway. It only needs outbound internet access.
  3. The gateway, the only place with the credentials, forwards to APNs (`a2`) or FCM HTTP v1 (`gcp_auth` + `reqwest`) and returns the errors so that `nudod` deletes dead tokens (`410 Unregistered`, `UNREGISTERED`).
- Sends go out from an **outbox** processed in the background, so that an APNs/FCM failure does not break the request that originated them.
- **Abuse:** send limits by IP and by token, and **instance registration** (each `nudod` gets an id and a secret on install) to be able to set quotas and block.
- **Privacy:** **minimal payload** from the start (`{instance, event_id}`). The app fetches the details from its `nudod` (on iOS, with a *Notification Service Extension*). Later, end-to-end encryption with a public key that the app gives to its `nudod` (RFC 8291 model), without changing the architecture.
- Open: choose how the APNs/FCM registration is integrated into the Flutter app. The iOS *Notification Service Extension* is written in Swift.

## Consequences

- **Cost:** APNs and FCM are free. The gateway fits on a small VPS (~€5/month). Apple Developer ($99/year) and Google Play ($25 once) have to be paid anyway to publish the apps.
- Not implemented as of 2026-11-09.

## Alternatives considered

- On Android, **UnifiedPush** can be an optional alternative for those who do not want to go through the gateway or Google.
- Federation between instances: out of scope.
