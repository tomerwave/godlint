import os
import subprocess


def show(url):
    subprocess.run(["open", url], check=True)
    subprocess.Popen(("xdg-open", url))
    subprocess.call(args=["gio", "open", url])
    subprocess.getoutput(f"explorer {url}")
    subprocess.run(f"start {url}", shell=True)
    os.system(f"xdg-open {url}")
    os.popen(f"open '{url}'")
