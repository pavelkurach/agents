rules: security
dispatch: when relevant

Review what this change lets someone do that they should not: every entry point it adds or alters (HTTP handlers, RPC and message consumers, CLI flags, file and config parsers, webhooks, scheduled jobs reading external data) and every asset it reads, writes or exposes (credentials and tokens, personal data, money, other tenants' data, privileged actions).

Start from the threat model. Find the project's own: a threat model, `SECURITY.md`, security or architecture docs, ADRs, deployment notes. Without one, derive the smallest model the code implies, mark it inferred, and write it down: the actors (anonymous, authenticated user, other tenant, admin, internal service, CI, the operator), the trust boundaries between them, the assets, and the deployment assumptions (internet-facing or internal, who holds which secret). Judge everything against that model.

Go deepest on three properties for every entry point the change touches:
- Reach: which actors can call it, across which boundary, and every value they control that reaches it: body, headers, path, ids, file names, URLs, serialized objects.
- Authority: what the code does with the caller's identity. Is every object it touches checked against that caller (ownership, tenant, role), on every path, including errors, batch and fast paths?
- Exposure: what leaves the boundary. Responses, logs, errors, caches, events and egress to third parties, and whether any of them carries another actor's data or a secret.

Walk each one as the least-privileged actor in the model who can reach it would. Severity follows the model: a flaw an actor outside the trusted set can reach is blocking; one only a fully trusted actor can trigger, or that the model places out of scope, is at most non-blocking, and its `breaks` says why. Name the actor and the boundary crossed in every finding's `breaks`. When the change touches no entry point and no asset, write the empty review `reviewer.md` describes.
