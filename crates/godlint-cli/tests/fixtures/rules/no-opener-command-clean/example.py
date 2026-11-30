import subprocess
import webbrowser


def show(url):
    webbrowser.open(url)
    with open(url) as handle:
        handle.read()
    subprocess.run(["git", "status"])
    subprocess.run([*opener, url])
    subprocess.run(command)
    os.startfile(url)
