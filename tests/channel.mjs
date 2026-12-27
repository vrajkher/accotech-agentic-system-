// Execute the real plugin handler with a synthetic OpenClaw command context.
import plugin from "../integrations/openclaw/index.js";
import assert from "node:assert/strict";
let command;
plugin.register({
  registerCommand(c) {
    command = c;
  },
});
assert.equal(command.requireAuth, true);
const ctx = {
  channel: "example",
  accountId: "demo",
  senderId: "user1",
  sessionKey: "isolated-session",
  isAuthorizedSender: true,
  args: process.argv.slice(2).join(" "),
};
assert.equal(
  (await command.handler({ ...ctx, isAuthorizedSender: false })).suppressReply,
  true,
);
console.log(JSON.stringify(await command.handler(ctx)));
