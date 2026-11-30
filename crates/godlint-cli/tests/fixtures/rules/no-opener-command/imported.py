from subprocess import check_output, run


def show(url):
    run(["kde-open", url])
    check_output(["cmd.exe", "/C", "START", url])
