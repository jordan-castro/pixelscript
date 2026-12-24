// Copyright 2026 Jordan Castro <jordan@grupojvm.com>
//
// Licensed under the Apache License, Version 2.0 (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at
//
// http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software distributed under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the License for the specific language governing permissions and limitations under the License.
//
// cargo test --test test_pxsjson --no-default-features --features "python,pxs-debug,testing,include-core" -- --nocapture --test-threads=1

#[cfg(test)]
#[allow(unused)]
mod tests {
    use pixelscript::{
        pxs_addfunc, pxs_addmod, pxs_arg, pxs_core_initall, pxs_finalize, pxs_freearena, pxs_getrt, pxs_getstring, pxs_initialize, pxs_isstring, pxs_json_decode, pxs_listadd, pxs_new_shallowcopy, pxs_newarena, pxs_newlist, pxs_newmod, pxs_newnull, shared::{module::pxs_Module, pxs_Runtime, utils, var::pxs_VarT},
    };
    use etffi::{cstring::CStringSafe, borrow_string, create_raw_string, free_raw_string, own_string, ptr_magic::PtrMagic};

    fn print_helper(lang: &str) {
        println!("====================== {lang} ===================");
    }

    extern "C" fn json_caller(args: pxs_VarT) -> pxs_VarT {
        let pot_string = pxs_arg(args, 0);

        if pxs_isstring(pot_string) {
            let contents = own_string!(pxs_getstring(pot_string));
            println!("JSON STRING CONTENTS: {contents}");
            // Try converting into JSON.
            let new_args = pxs_newlist();
            pxs_listadd(new_args, pxs_new_shallowcopy(pot_string));
            let json_conversion = pxs_json_decode(pxs_getrt(args), new_args);
            return json_conversion;
        } else {
            println!("JSON: 'Not a JSON dude'");
        }

        pxs_newnull()
    }

    fn test_python() {
        let script = r#"
from pxs import *
from pxs2 import json_test

try: 
    json_test('')
except BaseException as e:
    pass
passert(json_test('{}') == {}, "empty object is not empty object")
passert(json_test('{"dude": "perfect"}') == {"dude": "perfect"}, "object is not the same")
passert(json_test(None) == None, "none is not none")
print('Working Python')
"#;
        let res = utils::execute_code(script, "<test>", pxs_Runtime::pxs_Python);
        assert!(res.is_null(), "Python error is not null: {:#?}", res);
    }

    #[test]
    fn run_test() {
        println!();
        pxs_initialize();
        pxs_core_initall();
        // utils::setup_pxs();

        let pxs2mod = pxs_newmod(c"pxs2".as_ptr());
        pxs_addfunc(pxs2mod, c"json_test".as_ptr(), json_caller);
        pxs_addmod(pxs2mod);

        print_helper("PYTHON");
        test_python();

        pxs_finalize();
    }
}
