import open from "open";
import fs from "node:fs";
import { spawn } from "node:child_process";

export async function show(url) {
  await open(url);
  fs.open(url, "r", () => {});
  spawn("git", ["status"]);
  spawn(program, [url]);
  spawn("cmd", ["/c", "dir"]);
}
