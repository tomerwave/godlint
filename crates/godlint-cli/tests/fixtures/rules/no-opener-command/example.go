package viewer

import (
	"context"
	"os/exec"
)

func show(ctx context.Context, url string) {
	exec.Command("xdg-open", url).Run()
	exec.Command("cmd", "/c", "start", url).Run()
	exec.Command("rundll32", "url.dll,FileProtocolHandler", url).Run()
	exec.CommandContext(ctx, "open", url).Run()
	exec.Command("gio", "open", url).Run()
}
