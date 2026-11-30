package viewer

import (
	"os"
	"os/exec"

	"github.com/pkg/browser"
)

func show(url string) {
	browser.OpenURL(url)
	exec.Command("git", "status").Run()
	exec.Command("gio", "info", url).Run()
	exec.Command("cmd", "/c", "dir").Run()
	exec.Command("rundll32", "shell32.dll,Control_RunDLL").Run()
	os.Open(url)
}
