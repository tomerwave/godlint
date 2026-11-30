import subprocess


def preview(path):
    subprocess.run(["open", path])
