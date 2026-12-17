// Copyright 2026 Jordan Castro <jordan@grupojvm.com>
//
// Licensed under the Apache License, Version 2.0 (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at
//
// http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software distributed under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the License for the specific language governing permissions and limitations under the License.
//
// cargo test --test test_staticmethod --no-default-features --features "lua,python,js,pxs-debug,testing" -- --nocapture --test-threads=1

#[cfg(test)]
#[allow(unused)]
mod tests {
    use pixelscript::{
        pxs_addmod, pxs_addobject, pxs_addvar, pxs_argc, pxs_finalize, pxs_freearena, pxs_initialize, pxs_newarena, pxs_newfactory, pxs_newhost, pxs_newint, pxs_newlist, pxs_newmod, pxs_newobject, pxs_newstring, pxs_object_add_staticfunc, pxs_object_add_staticvar, pxs_object_asenum, shared::{module::pxs_Module, pxs_Opaque, pxs_Runtime, utils, var::{pxs_Var, pxs_VarT}},
    };
    use etffi::{cstring::CStringSafe, borrow_string, create_raw_string, free_raw_string, own_string, ptr_magic::PtrMagic};

    fn print_helper(lang: &str) {
        println!("====================== {lang} ===================");
    }

    fn test_python() {
        let script = r#"
from pxs_enum import Color
from pxs import *

print(Color.color())
print('Working Python')
"#;
        let res = utils::execute_code(script, "<test>", pxs_Runtime::pxs_Python);
        assert!(res.is_null(), "Python error is not null: {:#?}", res);
    }

    fn test_lua() {
        let script = r#"
local pxs = require('pxs')
local pxs_enum = require('pxs_enum')


pxs.print(pxs_enum.Color.color())
pxs.print('Working Lua')
"#;
        let res = utils::execute_code(script, "<test>", pxs_Runtime::pxs_Lua);
        assert!(res.is_null(), "Lua error is not null: {:#?}", res);
    }

    fn test_js() {
        let script = r#"
import * as pxs from 'pxs';
import {Color} from 'pxs_enum';

pxs.print(Color.color());
pxs.print('Working JS');
"#;
        let res = utils::execute_code(script, "<test>", pxs_Runtime::pxs_JavaScript);
        assert!(res.is_null(), "JS error is not null: {:#?}", res);
    }

    struct Color {

    }

    extern "C" fn free_color(ptr: pxs_Opaque) {
        let _ = unsafe { Color::from_raw_void(ptr) };
    }

    impl PtrMagic for Color {}

    extern "C" fn color_method(args: pxs_VarT) -> pxs_VarT {
        println!("{}", pxs_argc(args));
        println!("{:#?}", unsafe { pxs_Var::from_borrow(args) });
        assert!(pxs_argc(args) == 0, "Just runtime!"); // Just runtime
        pxs_newstring(c"ColorMethod!".as_ptr())
    }

    extern "C" fn color(args: pxs_VarT) -> pxs_VarT {
        let cl = Color{}.into_void();
        let ptr = pxs_newobject(cl, free_color, c"Color".as_ptr());
        pxs_object_add_staticfunc(ptr, c"color".as_ptr(), color_method);

        pxs_newhost(ptr)
    }

    fn setup_enum() {
        let module = pxs_newmod(c"pxs_enum".as_ptr());
        pxs_addvar(module, c"Color".as_ptr(), pxs_newfactory(color, pxs_newlist()));
        pxs_addmod(module);
    }

    #[test]
    fn run_test() {
        println!();
        pxs_initialize();
        utils::setup_pxs();
        setup_enum();

        print_helper("PYTHON");
        test_python();
        print_helper("LUA");
        test_lua();
        print_helper("JS");
        test_js();

        pxs_finalize();
    }
}
