const cp = require("child_process");

function show(url) {
  cp.spawn("open", [url]);
  cp.execFile("cmd", ["/c", "start", "", url]);
  cp.exec(`xdg-open ${url}`);
}
