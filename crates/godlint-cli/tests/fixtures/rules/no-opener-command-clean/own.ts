import { execFile } from "node:child_process";

function spawn(program: string, args: string[]): void {
  execFile(program, args);
}

export function show(url: string): void {
  spawn("open", [url]);
}
