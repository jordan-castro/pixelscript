use std::io::{self, Write};

use etffi::{cstring::CStringSafe, own_string, ptr_magic::PtrMagic};

use crate::{
    get_self, pxs_addfunc, pxs_addobject, pxs_arenaput, pxs_arg, pxs_argc,
    pxs_core::PxsCoreType,
    pxs_freearena, pxs_getbool, pxs_getrt, pxs_getstring, pxs_gettype, pxs_isbool, pxs_islist,
    pxs_isobject, pxs_isstring, pxs_listadd, pxs_listget, pxs_listlen, pxs_new_shallowcopy,
    pxs_newarena, pxs_newbool, pxs_newcopy, pxs_newexception, pxs_newhost, pxs_newlist,
    pxs_newnull, pxs_newstring, pxs_newtype, pxs_object_addfunc, pxs_object_addprop,
    pxs_smart_getstring,
    shared::{module::pxs_Module, pxs_Opaque, var::pxs_VarT},
};

struct Logger {
    seperator: String,
    end_line: bool,
}

impl PtrMagic for Logger {}

/// @pxs(#`pxs-logger`)
/// Write to stdout.
impl Logger {
    /// @private
    extern "C" fn free(ptr: pxs_Opaque) {
        if !ptr.is_null() {
            let _ = unsafe { Logger::from_raw_void(ptr) };
        }
    }

    /// @pxs(Logger)
    /// @args(sep:pxs_String=" "(optional seperator), end_line:pxs_Bool=true(optional to print a \n after.))
    /// Create a new logger
    /// @return(#`pxs-logger`)
    extern "C" fn new(args: pxs_VarT) -> pxs_VarT {
        // Get seperator if any
        let sep = if pxs_isstring(pxs_arg(args, 0)) {
            own_string!(pxs_getstring(pxs_arg(args, 0)))
        } else {
            " ".to_string()
        };
        // Check if a end line
        let end_line = if pxs_isbool(pxs_arg(args, 1)) {
            pxs_getbool(pxs_arg(args, 1))
        } else {
            true
        };

        // Setup dog
        let logger = Logger {
            seperator: sep,
            end_line,
        }
        .into_void();
        let obj = pxs_newtype(
            logger,
            Logger::free,
            c"Logger".as_ptr(),
            PxsCoreType::Logger as i32,
        );

        // Methods
        pxs_object_addfunc(obj, c"print".as_ptr(), Logger::print);
        // Props
        pxs_object_addprop(obj, c"seperator".as_ptr(), Logger::seperator_prop);
        pxs_object_addprop(obj, c"end_line".as_ptr(), Logger::end_line_prop);

        pxs_newhost(obj)
    }

    /// @pxs
    /// @classmethod #`pxs-logger`
    /// @except
    /// @self
    /// @args(...)
    /// Handle print.
    extern "C" fn print(args: pxs_VarT) -> pxs_VarT {
        // Get this
        let thisp = pxs_gettype(
            pxs_getrt(args),
            pxs_arg(args, 0),
            PxsCoreType::Logger as i32,
        );
        if thisp.is_null() {
            return pxs_newexception(c"Self required".as_ptr());
        }
        let this = unsafe { Self::from_borrow_void(thisp) };

        // args
        let mut msg = String::new();
        let rt = pxs_getrt(args);
        let argc = pxs_argc(args);
        for i in 1..argc {
            let arg = pxs_arg(args, i as i32);
            // Skip 0 since it is `this`.
            let contents = own_string!(pxs_smart_getstring(rt, arg));
            msg.push_str(&contents);
            if i < argc - 1 {
                msg.push_str(&this.seperator);
            }
        }

        if this.end_line {
            msg.push_str("\n");
        }

        // Print
        print!("{msg}");

        pxs_newnull()
    }

    /// @pxs
    /// @classmethod #`pxs-logger`
    /// @except
    /// @args(new_seperator:pxs_String(the new seperator.))
    /// @prop seperator
    /// seperator prop
    /// @return(pxs_String)
    extern "C" fn seperator_prop(args: pxs_VarT) -> pxs_VarT {
        let thisp = pxs_gettype(
            pxs_getrt(args),
            pxs_arg(args, 0),
            PxsCoreType::Logger as i32,
        );
        if thisp.is_null() {
            return pxs_newexception(c"Self required".as_ptr());
        }
        let this = unsafe { Self::from_borrow_void(thisp) };

        if pxs_argc(args) == 1 {
            // Get
            let mut cstring = CStringSafe::new();
            pxs_newstring(cstring.new_string(&this.seperator))
        } else {
            // Set
            let arg = pxs_arg(args, 1);
            if !pxs_isstring(arg) {
                return pxs_newexception(c"Expected String".as_ptr());
            }

            let new_sep = own_string!(pxs_getstring(arg));
            this.seperator = new_sep;

            pxs_newnull()
        }
    }

    /// @pxs
    /// @classmethod #`pxs-logger`
    /// @except
    /// @self
    /// @args(end_line:pxs_Bool(add a '\n' or not))
    /// @prop end_line
    /// end_line prop
    ///
    /// @return(pxs_Bool)
    extern "C" fn end_line_prop(args: pxs_VarT) -> pxs_VarT {
        let thisp = pxs_gettype(
            pxs_getrt(args),
            pxs_arg(args, 0),
            PxsCoreType::Logger as i32,
        );
        if thisp.is_null() {
            return pxs_newexception(c"Self required".as_ptr());
        }
        let this = unsafe { Self::from_borrow_void(thisp) };

        if pxs_argc(args) == 1 {
            // Get
            pxs_newbool(this.end_line)
        } else {
            // Set
            let arg = pxs_arg(args, 1);
            if !pxs_isbool(arg) {
                return pxs_newexception(c"Expected bool".as_ptr());
            }

            let n = pxs_getbool(arg);
            this.end_line = n;

            pxs_newnull()
        }
    }
}

/// @pxs
/// @except
/// @args(..., n[0]:#`pxs-logger`)
/// Print to stdout. Pass in `Logger` as first instance to override default.
extern "C" fn print(args: pxs_VarT) -> pxs_VarT {
    let rt = pxs_getrt(args);
    let arena = pxs_newarena();
    let mut skip_0 = false;
    // Check for logger
    let log_ptr = {
        // Make sure its actually a object.
        let arg = pxs_arg(args, 0);
        let pos = if pxs_isobject(arg) {
            // Get pointer
            pxs_gettype(rt, arg, PxsCoreType::Logger as i32)
        } else {
            core::ptr::null_mut()
        };
        if pos.is_null() {
            // Create one
            let nargs = pxs_arenaput(arena, pxs_newlist());
            pxs_listadd(nargs, pxs_newcopy(rt));
            Logger::new(nargs)
            // res
        } else {
            skip_0 = true;
            pxs_arg(args, 0)
        }
    };

    let nargs = pxs_arenaput(arena, pxs_newlist());
    pxs_listadd(nargs, pxs_newcopy(rt));
    if skip_0 {
        pxs_listadd(nargs, pxs_new_shallowcopy(log_ptr));
    } else {
        pxs_listadd(nargs, log_ptr);
    }

    for i in 0..pxs_argc(args) {
        if i == 0 && skip_0 {
            continue;
        }
        pxs_listadd(nargs, pxs_new_shallowcopy(pxs_arg(args, i as i32)));
    }

    // Now pass it to be called.
    let res = Logger::print(nargs);
    pxs_freearena(arena);
    res
}

/// @pxs
/// @args(expr:pxs_Bool(the expression being evaluated), msg:pxs_String(if failed error this))
/// @except
/// Error if expression is not true
/// @return(pxs_Exception)
extern "C" fn passert(args: pxs_VarT) -> pxs_VarT {
    let expr = pxs_arg(args, 0);
    if !pxs_isbool(expr) {
        return pxs_newexception(c"Expected boolean".as_ptr());
    }
    let msg = pxs_arg(args, 1);
    if !pxs_isstring(msg) {
        return pxs_newexception(c"Expected String".as_ptr());
    }
    let msg: String = own_string!(pxs_getstring(msg));

    if !pxs_getbool(expr) {
        let mut cstring = CStringSafe::new();
        return pxs_newexception(cstring.new_string(&msg));
    }

    pxs_newnull()
}

/// @pxs(Flag)
/// Hold Flag types (-)(--)
#[derive(Clone)]
struct Flag {
    key: String,
    value: String,
}

/// @pxs(ArgParser)
/// Parse command line arguments. To construct one, pass in a `pxs_List[pxs_String]`
struct ArgParser {
    flags: Vec<Flag>,
    args: Vec<String>,
    step_idx: u32,
}

impl PtrMagic for Flag {}
impl PtrMagic for ArgParser {}

impl Flag {
    extern "C" fn free_flag(ptr: pxs_Opaque) {
        if !ptr.is_null() {
            let _ = unsafe { Self::from_raw_void(ptr) };
        }
    }

    /// @pxs
    /// @classmethod(#`Flag`)
    /// @prop(get) the string value.
    /// @return(pxs_String) the value.
    /// @except
    /// Get the value on the flag.
    extern "C" fn value(args: pxs_VarT) -> pxs_VarT {
        let this = get_self!(args, PxsCoreType::Flag as i32);
        let mut cstring = CStringSafe::new();
        pxs_newstring(cstring.new_string(&this.value))
    }

    fn new(key: String, value: String) -> Self {
        Self { key, value }
    }

    fn into_pxs(flag: Flag) -> pxs_VarT {
        let obj = pxs_newtype(
            flag.into_void(),
            Self::free_flag,
            c"Flag".as_ptr(),
            PxsCoreType::Flag as i32,
        );

        // Properties
        pxs_object_addprop(obj, c"value".as_ptr(), Self::value);

        pxs_newhost(obj)
    }
}

impl ArgParser {
    extern "C" fn free_argparser(ptr: pxs_Opaque) {
        if !ptr.is_null() {
            let _ = unsafe { Self::from_raw_void(ptr) };
        }
    }

    extern "C" fn new(args: pxs_VarT) -> pxs_VarT {
        let strings = pxs_arg(args, 0);
        if !pxs_islist(strings) {
            return pxs_newexception(c"Expected List".as_ptr());
        }

        let mut flags = vec![];
        let mut args = vec![];

        let argc = pxs_listlen(strings);
        // Check list is strings though
        for i in 0..argc {
            // Grab the item, do a type check.
            let item = pxs_listget(strings, i);
            if !pxs_isstring(pxs_listget(strings, i)) {
                return pxs_newexception(c"Expected List[String]".as_ptr());
            }

            let string = own_string!(pxs_getstring(item));

            if string.starts_with("--") || string.starts_with("-") && i < argc {
                let next_val = pxs_listget(strings, i + 1);
                if !pxs_isstring(next_val) {
                    continue;
                }
                flags.push(Flag::new(string, own_string!(pxs_getstring(next_val))));
                continue;
            } else {
                args.push(string);
            }
        }

        let parser = ArgParser {
            flags,
            args,
            step_idx: 0,
        };
        let obj = pxs_newtype(
            parser.into_void(),
            Self::free_argparser,
            c"ArgParser".as_ptr(),
            PxsCoreType::ArgParser as i32,
        );

        // Functions
        pxs_object_addfunc(obj, c"get_flag".as_ptr(), Self::get_flag);
        pxs_object_addfunc(obj, c"next_arg".as_ptr(), Self::next_arg);
        pxs_object_addfunc(obj, c"current_arg".as_ptr(), Self::current_arg);

        pxs_newhost(obj)
    }

    /// @pxs
    /// @self
    /// @exception
    /// @classmethod(#`ArgParser`)
    /// @args(key:pxs_List[pxs_String](A list of strings to try and find a flag by.))
    /// @return(#`Flag`?) A clone of the flag, not the direct pointer.
    extern "C" fn get_flag(args: pxs_VarT) -> pxs_VarT {
        let this = get_self!(args, PxsCoreType::ArgParser);
        let strings = pxs_arg(args, 1);
        if !pxs_islist(strings) {
            return pxs_newexception(c"Expected List[String]".as_ptr());
        }

        for i in 0..pxs_listlen(strings) {
            let item = pxs_listget(strings, i);
            if !pxs_isstring(item) {
                return pxs_newexception(c"Epected List[String]".as_ptr());
            }
            let string = own_string!(pxs_getstring(item));

            // Search for key in flags
            let mut flag = this.flags.iter().filter(|f| f.key == string);
            if let Some(f) = flag.next() {
                return Flag::into_pxs(f.clone());
            }
        }

        pxs_newnull()
    }

    /// @pxs
    /// @classmethod(#`ArgParser`)
    /// @except
    /// @self
    /// @return(pxs_String) The current argument.
    /// Get the current argument and move the cursor along.
    extern "C" fn next_arg(args: pxs_VarT) -> pxs_VarT {
        let this = get_self!(args, PxsCoreType::ArgParser);
        let argc = this.args.len() as u32;
        if argc == 0 {
            return pxs_newnull();
        }

        if this.step_idx > argc - 1 {
            return pxs_newnull();
        }

        let idx = this.step_idx;
        this.step_idx += 1;

        let mut cstring = CStringSafe::new();
        let arg = this.args[idx as usize].clone();
        pxs_newstring(cstring.new_string(&arg))
    }

    /// @pxs
    /// @classmethod(#`ArgParser`)
    /// @except
    /// @self
    /// @return(pxs_String) The current argument.
    /// Get the current argument without moving the cursor.
    extern "C" fn current_arg(args: pxs_VarT) -> pxs_VarT {
        let this = get_self!(args, PxsCoreType::ArgParser);
        if this.args.len() == 0 {
            return pxs_newnull();
        }
        let mut cstring = CStringSafe::new();
        if this.step_idx == 0 {
            pxs_newstring(cstring.new_string(&this.args[0].clone()))
        } else {
            // TODO(jc): I copied this over from yoyos python script. Not sure if -1 is actually right.
            pxs_newstring(cstring.new_string(&this.args[(this.step_idx - 1) as usize].clone()))
        }
    } 
}

/// @pxs
/// @args(input:pxs_String(optional input to print BEFORE reading the line.))
/// @return(pxs_String) the users input.
/// Read user input.
extern "C" fn readln(args: pxs_VarT) -> pxs_VarT {
    // Check for input.
    let mut cstring = CStringSafe::new();
    if pxs_argc(args) == 1 {
        let input = pxs_arg(args, 0);
        if !pxs_isstring(input) {
            return pxs_newexception(c"Expected String".as_ptr());
        }
        let string = own_string!(pxs_getstring(input));
        print!("{string}");
        let res = io::stdout().flush();
        if res.is_err() {
            return pxs_newexception(cstring.new_string(&format!("{}", res.unwrap_err().to_string())));
        }
    }

    let mut user_input = String::new();
    let res=  io::stdin().read_line(&mut user_input);
    if res.is_err() {
        return pxs_newexception(cstring.new_string(&format!("{}", res.unwrap_err().to_string())));
    }

    pxs_newstring(cstring.new_string(&user_input.trim()))
}


/// @private
/// Add `pxs` module functions and objects.
/// Without this, it will not be possible to print or assert in scripts.
pub(crate) fn init(module: *mut pxs_Module) {
    // Methods
    pxs_addfunc(module, c"print".as_ptr(), print);
    pxs_addfunc(module, c"passert".as_ptr(), passert);
    pxs_addfunc(module, c"readln".as_ptr(), readln);

    // Objects
    pxs_addobject(module, c"Logger".as_ptr(), Logger::new);
    pxs_addobject(module, c"ArgParser".as_ptr(), ArgParser::new);
}
