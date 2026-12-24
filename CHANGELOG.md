# Changelog (since 0.6.0)

## 0.6.0
- Removed runtime dependencies (anyhow, mlua).
- Use C lua bindings via ffi.
- Each thread gets its own language state (including pixelscript state).
- Remove (os, io, debug) from lua runtime.

## 0.6.1
- Remove lua module loaders (2,3,4)
    - 2 path searcher
    - 3 c searcher
    - 4 all searcher
- Added VFS loader for lua files.

## 0.6.2
- Update `pxs_tostring` to catch `pxs_VarNull` without routing it.
- Cleaned `scripts/build.py`
- Created `pixelscript_cpp.hpp` header.
- Updated `pxs_LoadFileFn` to return `pxs_VarT`

## 0.6.3
- Fixed `LUA_*` being added to `pixelscript.h`
- Created `pxs_utils` in libs
- Created `pxs_python` in libs.
- Added `pxspython_importfile` and `pxspython_import` for safe rust interop.
- Include `pixelscript_m.h` in `pixelscript_cpp.hpp`
- Free the error message in `consume_error`.
- Add `HWrapper` to `pixelscript_cpp.hpp` wrapper.
- Added `PXSVariant` to `pixelscript_cpp.hpp` wrapper.
- Added internal `etffi` dep.
- Added `pxs_getidx`.
- Added `pxs_evalnamed`.
- Added `require` function to JS backend for commonJS support.
- Added `js_commonjs` feature.
- Wrapped `pxs_json` in feature tag in JS backend.

## 0.6.4
- Added `pxs_newtype` to combat UB in `pxs_HostObject` retrival.
- Added `pxs_gettype` that retrieves `pxs_HostObject` and only returns if the type matches.
- Change luas VFS module loader to be raw string. This lets the host handle `/` or `.` as they like.

## 0.6.5
- Added `pxs_addfuncs` method to add the same function with different names. This is useful for adding tostring methods.
- Added `scripts/bench.py` to run and display benchmarks.
- Made it so that `pxs_getstring` won't panic.
- renamed `core` to `pxs_core`.
- added `pxs_arg` to be shorthand for `pxs_listget(args, i - 1)`
- Added `pxs_getrt` to be shorthand for `pxs_listget(args, 0)`
- Added memory helpers:
    - `pxs_newbytes` which creates a list of u8s from a void* of size and element size.
    - `pxs_copybytes` copies a list of items as good as possible (this is unsafe) because a list can have a float and bool
        anywyas, it copies the bytes into a void*
    - `pxs_varsize` get the size (in bytes) of a `pxs_VarT` 
    - `pxs_smart_getstring` get a *char from a `pxs_VarT` IF IT is not a string it will call `pxs_tostring` and handle the memory automatically.
    - `pxs_arena_putstr` puts a `char*` from pixelscript into a arena. Gets freed when `pxs_freearena` is called.
    - `pxs_Byte` to hold 1 byte of memory. 
    - `pxs_vartype` get the variable type.
- Added more `pxs` core modules. (behind feature flag.)
    - `pxs`
    - `pxs_os`
    - `pxs_http`
    - `pxs_shell`
    - `pxs_zip`
    - `pxs_fs`
- Added `test_bytes.rs`
- Added `test_yoyo.rs`
- removed `php` support. (Was never completed and it just got in the way.) I will add it back as a optional C++ module in 0.8
- Added `test_exception_in_chunk.rs`
- Updated doc comment for `pxs_newcopy` to be explicit about how the deleter is moved.
- Fixed module naming for grandchildren.
- Removed `c_tests` directory
- Added `cargo-zigbuild` support.
- Added `test_grandparent.rs` 
- Added `pxs_Exception` to `pxs_varsize`. Uses the same logic as `pxs_String`
- Updated README to not have docs for the CoreLib.
- Started Documentation.

## 0.6.6
- Add `read_env`, `set_env` to `pxs_os`
- Added `test_strings.rs` this is for testing the `pxs_tostring` method works for reals not for fakes.
- Added `test_exception.rs` this is for testing the `pxs_getstring` method works with exceptions too.
- Fixed `pxs_getstring` to work with exceptions.
- Migrated from globals, locals to just globals. Locals passed will override globals in compiled chunks. **BREAKING**
    - This means that any `__pxs__(globals, locals)` should be migrated to `__pxs__(args)`.
- Added `name` to `pxs_compile` for better debugging. **BREAKING**
- Updated pocketpy version to 2.2.0 from 2.1.8 
- Added pocketpy bindings.
- Moved pxs_core to be prefixed with `pxs` and uses dot notation now.
- Moved `pxs_http` (pxs.http now) module to be in rust using FFI.
- Added wasm support in `build.py`
- Added binary support in `build.py`
- Added lua bindings.
- Added quickjs bindings.
- Updated errors and exceptions in the JS backend.
    - errors now print out (name: stack).
    - Throw error when imported module not found.
- Added `pxs_addmod2` which lets the host language add a module to a specific runtime.
- Added `pxs_ModuleFlag` to C header.
- Added `test_addmod2.rs`
- Added working WASM.
- Added `pxswrap.js` to web/ for a helpful wrapper system for using pxs in WASM.
- Added web/
- Added web/docs
- Added `srcipts/make_js_bindings.py` to generate JS bindings
- Added `scripts/make_corelib.py` to generate `web/docs/corelib.html`.
- Made pxs_Var opaque.

## 0.7.2
- Added `pxs_cross` cross language support.

## 0.7.4
- Added enum language support.
- Added static method support
- Added static variable support.

## 0.7.4
- Added new pxs_pxsjson test. Testing out the JSON functionality specifically.
- Added new pxs_trycatch test. Ensuring `pxs_Exception` works as expected in try/catch blocks. 