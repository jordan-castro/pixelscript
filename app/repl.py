from pxs.cross import access, LUA, PYTHON, JS
from pxs import print, readln


def _setup_runtime(runtime: int, rt):
    code = ""
    if runtime == LUA:
        code = "pxs = require('pxs')"
    elif runtime == PYTHON:
        code = "import pxs"
        rt._exec(code, "<repl>")
        return
    elif runtime == JS:
        code = "const pxs = require('pxs');"
    else:
        raise Exception("Runtime not supported")

    # run the code
    rt._eval(code, "<repl>")


def repl(arg_parser):
    # Get language
    language = (arg_parser.next_arg() or "").lower()
    runtime = -1
    if language == "py" or language == "python":
        runtime = PYTHON
    elif language == "lua":
        runtime = LUA
    elif language == "js" or language == "javascript":
        runtime = JS
    
    if runtime == -1:
        raise Exception("Runtime not supported")

    rt = access(runtime)

    _setup_runtime(runtime, rt)

    while True:
        line:str = readln("> ")

        if line.lower() == "quit":
            return

        if len(line) == 0:
            continue

        res = None
        if runtime == PYTHON:
            res = rt._exec(line, "<repl>")
        else:
            res = rt._eval(line, "<repl>")
        if res:
            print(res)