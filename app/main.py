from pxs import print, ArgParser
from pxs import os
import repl
import run
import build


VERSION = "0.7.1"

USAGE = f"""pxs v{VERSION}
A multi language runtime, repl, and compiler.

-h, --help              Get this message

repl <language>             Start a repl.
<file>                      Run a specific file. Language is determined
build --script <script>     Build the current program. It uses a build script. <script> is optional.
"""

args = ArgParser(os.args)

args.next_arg()

command = args.next_arg()

try:
    match command:
        case 'repl':
            repl.repl(args)
        case 'build':
            build.build(args)
        case _:
            # just run a file.
            run.run(args)

except Exception as e:
    print(str(e))


# while True:
    # arg = args.next_arg()
    # if arg is None:
        # break
    # print(arg)