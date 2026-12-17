// Copyright 2026 Jordan Castro <jordan@grupojvm.com>
//
// Licensed under the Apache License, Version 2.0 (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at
//
// http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software distributed under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the License for the specific language governing permissions and limitations under the License.
//
use std::{
    collections::HashMap, ops::{BitAnd, BitOr}, os::raw::c_void, ptr, sync::{Arc, Mutex}
};

use etffi::ptr_magic::ThreadSafePointer;

use crate::shared::{PtrMagic, module::{ModuleCallback, ModuleVariable}, var::{default_deleter, pxs_DeleterFn, pxs_Var}};

/// Flags for `ObjectCallback`.
/// 
/// Define how to setup the object in backend.
/// 
/// When `UsesId`, the callback should use `_pxs_ptr`.
/// When `UsesRef`, the callback should use the language reference.
/// When `IsProp`, the callback should be used as a getter/setter.
/// When `IsStatic`, the callback should be used as a Static method. Which means it wont have `self`.
pub enum ObjectFlags {
    UsesId = 1 << 0,
    UsesRef = 1 << 1,
    IsProp = 1 << 2,
    IsStatic = 1 << 3
}

impl BitOr for ObjectFlags {
    type Output = u8;

    fn bitor(self, rhs: Self) -> Self::Output {
        (self as u8) | (rhs as u8)
    }
}

impl BitAnd for ObjectFlags {
    type Output = u8;

    fn bitand(self, rhs: Self) -> Self::Output {
        (self as u8) & (rhs as u8)
    }
}

/// What objects use for callbacks. They are wrappers around ModuleCallbck.
/// 
/// When `is_id` is true, when setting up this callback it should pass the `_pxs_ptr`.
/// Otherwise it will pass the actual language reference.
/// 
/// When `is_prop` is true, the method will act as a property. 
/// 
/// When `is_static` is true, the method will act as a static method and will not receive `self`.
#[derive(Clone)]
pub struct ObjectCallback {
    /// The internal callback structure (same as module.)
    pub cbk: ModuleCallback,
    /// Flags for determining how a object method should be defined
    pub flags: u8
}

/// A PixelScript Object.
///
/// The way this works is via the host, a Pseudo type can be created. So when the scripting
/// language interacts with the object, it calls it's pseudo methods.
///
/// example:
/// ```c
/// struct Person {
///     const char* name;
///     int age;
///
///     Person(const char* name, int age) {
///         this->name = name;
///         this->age = age;
///     }
///
///     void set_name(const char* name) {
///         this->name = name;
///     }
///
///     void set_age(int age) {
///         this->age = age;
///     }
///
///     int get_age() {
///         return this->age;
///     }
///
///     const char* get_name() {
///         return this->name;
///     }
/// };
///
/// void free_person(void* p) {
///     // TODO
/// }
/// pxs_VarT person_set_name(pxs_VarT args) {
///     void* self = pxs_gethost(pxs_arg(args, 0));
///     Person* p = (Person*)self;
///     p->set_name(pxs_getstring(pxs_arg(args, 1)));
///     return NULL;
/// }
/// pxs_VarT new_person(int argc, Var** argv, void* opaque) {
///     Person* p = malloc();
///     pxs_PixelObject* object_ptr = pxs_newobject(p, free_person);
///     pxs_object_addfunc(object_ptr, "set_name", person_set_name);
///     return pxs_newhost(object_ptr);
/// }
///
/// // OOP base
/// pxs_addobject("Person", new_person);
///
/// // Or functional
/// pxs_addfunc("new_person", new_person);
/// ```
///
/// In a JS example:
/// ```js
/// let p = new Person("Jordan");
/// p.set_name("James");
/// ```
///
/// This is why a Objects are more like Pseudo types than actual class/objects.
#[allow(non_camel_case_types)]
pub struct pxs_PixelObject {
    /// Type name (this is a hash)
    pub type_name: String,
    /// The Host pointer
    pub ptr: *mut c_void,
    /// The language object pointer.
    pub lang_ptr: Mutex<*mut c_void>,
    /// The PXS FREE METHOD. This SHOULD NEVER EVER EVER BE TOUCHED in Host code.
    pxs_free_method: Mutex<pxs_DeleterFn>,
    /// The Method for freeing
    pub free_method: pxs_DeleterFn,
    /// Callbacks with names.
    ///
    /// Important to note that a PixelObject can not have `static` callbacks.
    ///
    /// The first Var will always be the ptr.
    pub callbacks: Vec<ObjectCallback>,
    // PixelObject does not hold variables. They are all getters/

    /// Refernce Counting. This is internal reference counting PXS side.
    pub ref_count: Mutex<u16>,
    /// Optional type. < 0 == None.
    pub t: i32,
    /// Is enum
    pub is_enum: bool,
    /// Static variables assigned to the object.
    /// 
    /// When `is_enum` is true, these variables are treated as enum values.
    pub static_variables: Vec<ModuleVariable>
}

impl pxs_PixelObject {
    pub fn new(ptr: *mut c_void, free_method: pxs_DeleterFn, type_name: &str) -> Self {
        Self {
            ptr,
            free_method,
            callbacks: vec![],
            lang_ptr: Mutex::new(ptr::null_mut()),
            type_name: type_name.to_string(),
            pxs_free_method: Mutex::new(default_deleter),
            // TODO: Do I need to set this to 0?
            ref_count: Mutex::new(1),
            t: -1,
            is_enum: false,
            static_variables: vec![]
        }
    }

    pub fn new_type(ptr: *mut c_void, free_method: pxs_DeleterFn, type_name: &str, t: i32) -> Self {
        Self {
            ptr,
            free_method,
            callbacks: vec![],
            lang_ptr: Mutex::new(ptr::null_mut()),
            type_name: type_name.to_string(),
            pxs_free_method: Mutex::new(default_deleter),
            // TODO: Do I need to set this to 0?
            ref_count: Mutex::new(1),
            t,
            is_enum: false,
            static_variables: vec![]
        }
    }

    pub fn add_callback(&mut self, name: &str, full_name: &str, idx: i32, flags: u8) {
        self.callbacks.push(
            ObjectCallback {
                cbk: ModuleCallback {
            name: name.to_string(),
            full_name: full_name.to_string(),
            idx,
        }, flags});
    }

    pub fn update_lang_ptr(&self, n_ptr: *mut c_void) {
        let mut guard = self.lang_ptr.lock().unwrap();

        if !guard.is_null() {
            eprintln!("Can not mutate if ptr is already set.");
            return;
        }

        *guard = n_ptr;
    }

    /// Update pxs_free method
    pub fn update_pxs_free_method(&self, free_method: pxs_DeleterFn) {
        let mut guard = self.pxs_free_method.lock().unwrap();

        *guard = free_method;
    }

    /// Add to reference counting
    pub fn add_reference(&self) {
        let mut guard = self.ref_count.lock().unwrap();
        *guard += 1;
    }

    /// Remove from reference counting
    pub fn sub_reference(&self) -> u16 {
        let mut guard = self.ref_count.lock().unwrap();
        // Don't go below 0
        if *guard == 0 {
            return 0;
        }
        *guard -= 1;

        *guard
    }

    /// Check current ref count
    pub fn current_ref_count(&self) -> u16 {
        let guard = self.ref_count.lock().unwrap();
        return *guard;
    }

    /// Set this object to be a enum.
    pub fn set_is_enum(&mut self) {
        self.is_enum = true;
    }

    /// Add a static variable
    pub fn add_static_variable(&mut self, name: String, variable: pxs_Var) {
        self.static_variables.push(ModuleVariable { name, var: variable });
    }
}

impl PtrMagic for pxs_PixelObject {}
unsafe impl Send for pxs_PixelObject {}
unsafe impl Sync for pxs_PixelObject {}
impl Drop for pxs_PixelObject {
    fn drop(&mut self) {
        let mut lang_ptr = self.lang_ptr.lock().unwrap();
        if !lang_ptr.is_null() {
            // Free Language memory
            let pxs_free_method = self.pxs_free_method.get_mut().unwrap();
            unsafe { (pxs_free_method)(*lang_ptr); }
        }
        *lang_ptr = ptr::null_mut();
        if self.ptr.is_null() {
            return;
        }
        // pxs_debug!("Freeing ptr: {:#?}", self.ptr);
        // Free host memory
        unsafe {
            (self.free_method)(self.ptr);
        }
    }
}

/// Lookup state structure
pub struct ObjectLookup {
    /// Object hash shared between all runtimes.
    pub object_hash: HashMap<i32, Arc<pxs_PixelObject>>,
    /// next idx avail
    pub next_idx: i32
}

impl PtrMagic for ObjectLookup {}

thread_local! {
    /// The object lookup!
    static OBJECT_LOOKUP: ThreadSafePointer<ObjectLookup> = ThreadSafePointer::new_owned(new_object_lookup());
}

fn new_object_lookup() -> *mut ObjectLookup {
    ObjectLookup {
        object_hash: HashMap::new(),
        next_idx: 0,
    }.into_raw()
}

/// Get the Object lookup global state. Shared between all runtimes.
fn get_object_lookup() -> *mut ObjectLookup {
    OBJECT_LOOKUP.with(|mutex| {
        mutex.get_ptr()
    })
}

/// Apply reference counting to object in lookup.
pub(crate) fn apply_ref_count_delete(idx: i32) {
    let lookup = get_object_lookup();
    if let Some(object) = unsafe { (*lookup).object_hash.get(&idx) } {
        // Check # of references
        if object.sub_reference() == 0 {
            unsafe{(*lookup).object_hash.remove(&idx)};
        }
    }
}

/// Apply reference counting to a object in lookup.
/// Adds a new count if found.
pub(crate) fn apply_ref_count_alloc(idx: i32) {
    let lookup = get_object_lookup();
    // Check for object.
    if let Some(object) = unsafe {(*lookup).object_hash.get(&idx)} {
        object.add_reference();
    }
}

pub(crate) fn clear_object_lookup() {
    let lookup = get_object_lookup();
    unsafe {
        (*lookup).object_hash.clear();
        (*lookup).next_idx = 0;
    }
}

// add_object(Arc::clone(&pixel_arc))
pub(crate) fn lookup_add_object(pixel_obj: Arc<pxs_PixelObject>) -> i32 {
    let lookup = get_object_lookup();

    unsafe {
        let idx = (*lookup).next_idx;
        (*lookup).object_hash.insert(idx, Arc::clone(&pixel_obj));
        (*lookup).next_idx += 1;
        idx
    }
}

/// Get a PixelObject Arc
pub(crate) fn get_object(idx: i32) -> Option<Arc<pxs_PixelObject>> {
    let lookup = get_object_lookup();

    if let Some(res) = unsafe { (*lookup).object_hash.get(&idx) } {
        Some(res.to_owned())
    } else {
        None
    }
}

/// Object type.
pub type pxs_PixelObjectT = *mut pxs_PixelObject;