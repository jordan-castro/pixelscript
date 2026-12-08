from pxs import fs
from pxs.cross import access, LUA, PYTHON, JS


def run(arg_parser):
    file = arg_parser.current_arg()
    if not file:
        raise Exception("`run` expects a <file>.")

    runtime = -1
    match file.lower().split(".")[-1]:
        case "lua":
            runtime = LUA
        case "py":
            runtime = PYTHON
        case "js":
            runtime = JS

    if runtime == -1:
        raise Exception("file runtime not supported.")

    # open file
    contents = fs.read_file(file)

    rt = access(runtime)

    res = rt._exec(contents, file)

    if res:
        raise Exception(res)
    