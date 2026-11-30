import { execFileSync, spawnSync, execSync } from "node:child_process";

export function show(url: string): void {
  spawnSync("xdg-open", [url], { stdio: "ignore" });
  execFileSync("Explorer.EXE", [url]);
  execSync(`start "" ${url}`);
}

export function launch(url: string): void {
  Bun.spawn(["open", url]);
  Bun.spawnSync(["wslview", url]);
}
