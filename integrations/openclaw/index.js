// One plugin instance per isolated gateway profile. No finance credentials.
export default {
  id: "accotech-channel",
  name: "AccoTech channel",
  register(api) {
    api.registerCommand({
      name: "accotech",
      description: "Request or collect a reviewed AccoTech report",
      acceptsArgs: true,
      requireAuth: true,
      async handler(ctx) {
        const denied = { suppressReply: true };
        const token = process.env.ACCOTECH_CHANNEL_TOKEN;
        const route = {
          channel: ctx.channel,
          account: ctx.accountId,
          sender: ctx.senderId,
          conversation: ctx.sessionKey,
          thread: String(ctx.messageThreadId ?? "root"),
        };
        if (
          !ctx.isAuthorizedSender ||
          !token ||
          Object.values(route).some((v) => typeof v !== "string" || !v.trim())
        )
          return denied;
        const match = /^(summary|risk|collect) ([A-Za-z0-9_-]{1,80})$/.exec(
          ctx.args?.trim() ?? "",
        );
        if (!match) return denied;
        const [, action, event] = match;
        try {
          const response = await fetch("http://127.0.0.1:7331/v1/openclaw", {
            method: "POST",
            redirect: "error",
            signal: AbortSignal.timeout(5000),
            headers: {
              "Content-Type": "application/json",
              Authorization: "Bearer " + token,
            },
            body: JSON.stringify({ route, action, event }),
          });
          if (!response.ok || action !== "collect") return denied;
          const reply = await response.json();
          return reply.receipt && typeof reply.text === "string"
            ? { text: reply.text }
            : denied;
        } catch {
          return denied;
        }
      },
    });
  },
};
