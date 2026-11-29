//! Helper macros for quicker and more idiomatic construction and access to data structures.

/// A flexary macro for constructing `HashMap<&'static str, &'static str>` maps
#[macro_export]
macro_rules! static_map {
  ($( $key:expr_2021 => $val:expr_2021 ),*) => {{
    let mut map : HashMap<&'static str, &'static str> = HashMap::default();
    $( map.insert($key, $val); )*
    map
  }}
}

/// A flexary macro for constructing `HashMap<String, T>` maps, where `T` is generic.
#[macro_export]
macro_rules! map {
  ($( $key:expr_2021 => $val:expr_2021 ),*) => {{
    let mut map = HashMap::default();
    $( map.insert($key.to_string(), $val); )*
    map
  }}
}

/// A flexary macro for constructing `SymHashMap<Stored>` maps
#[macro_export]
macro_rules! stored_map {
  ($( $key:expr_2021 => $val:expr_2021 ),*) => {{
    let mut map : $crate::common::arena::SymHashMap<$crate::common::store::Stored> =
      $crate::common::arena::SymHashMap::default();
    $( map.insert($key, $val.into()); )*
    map
  }}
}

/// A flexary macro for constructing `SymHashMap<T>` maps
#[macro_export]
macro_rules! sym_map {
  ($( $key:expr_2021 => $val:expr_2021 ),*) => {{
    let mut map = $crate::common::arena::SymHashMap::default();
    $( map.insert($key, $val); )*
    map
  }}
}

/// A flexary macro for constructing `HashMap<String, T>` maps
#[macro_export]
macro_rules! string_keys_map {
  ($( $key:expr_2021 => $val:expr_2021 ),*) => {{
    let mut map = HashMap::default();
    $( map.insert($key.to_string(), $val.into()); )*
    map
  }}
}

/// A flexary macro for constructing `HashMap<String, String>` maps
#[macro_export]
macro_rules! string_map {
  ($( $key:expr_2021 => $val:expr_2021 ),*) => {{
    let mut map = HashMap::default();
    $( map.insert($key.to_string(), $val.to_string()); )*
    map
  }}
}

/// A flexary macro for constructing `HashMap<K, V>` maps, where `K` and `V` are both generic
/// (inferred at time of use)
#[macro_export]
macro_rules! raw_map {
  ($( $key:expr_2021 => $val:expr_2021 ),* $(,)?) => {{
    #[allow(unused_mut)]
    let mut map = HashMap::default();
    $( map.insert($key, $val); )*
    map
  }}
}

/// A flexary macro for constructing `HashMap<char, T>` maps, where `T` is generic
#[macro_export]
macro_rules! raw_char_map {
  ($( $key:literal => $val:expr_2021 ),*) => {{
    let mut map : HashMap<char,_> = HashMap::default();
    $( map.insert($key, $val); )*
    map
  }}
}

/// The `s!` macro is a briefer alias for `format!`
#[macro_export]
macro_rules! s {
  ($($arg : tt )*) => {format!($($arg)*)};
}

/// The `some!` macro transforms data in type `S` to `Option<Into<T>>` (always wrapping with `Some`)
#[macro_export]
macro_rules! some {
  ($arg:expr_2021) => {
    Some($arg.into())
  };
}

/// A variant on `vec!` where each argument receives an additional `.into()` call
/// best used with an outer context that explicitly provides the expected type, such as
/// ```
/// # use std::rc::Rc;
/// # use latexml_core::common::store::Stored;
/// # use latexml_core::mixvec;
/// let stored_vec : Vec<Stored> = mixvec!(1, true, "string");
/// ```
#[macro_export]
macro_rules! mixvec {
  ($( $val:expr_2021 ),*) => {{
    vec![ $($val.into()),*]
  }}
}

/// A variant on `mixvec!` where each argument receives an additional `.into()` call
/// best used with an outer context that explicitly provides the expected type, such as
/// ```
/// # use std::rc::Rc;
/// # use latexml_core::common::store::Stored;
/// # use latexml_core::mixrc;
/// let stored_vec : Rc<[Stored]> = mixrc!(1, true, "string");
/// ```
#[macro_export]
macro_rules! mixrc {
  ($( $val:expr_2021 ),*) => {{
    Rc::new([ $($val.into()),*])
  }}
}

/// Instantiates a `Font`, using the `Font` fields as keys, and calling `.into()` for each value.
/// The specification can be partial - missing fields are taken via the `Default` trait.
#[macro_export]
macro_rules! fontmap {
  ($($key:ident => $value:expr_2021),*) => (
    Font { $($key: Some($value.into()),)* .. Font::default() })
}

/// Simple generic helper for `HashSet<K,V>` creation
/// Source: <https://riptutorial.com/rust/example/4149/create-a-hashset-macro>
#[macro_export]
macro_rules! set {
    ( $( $x:expr_2021 ),* ) => {  // Match zero or more comma delimited items
        {
            // use rustc_hash::FxHashSet as HashSet;
            use rustc_hash::FxHashSet as HashSet;
            let mut temp_set = HashSet::default();  // Create a mutable HashSet
            $(
                temp_set.insert($x); // Insert each item matched into the HashSet
            )*
            temp_set // Return the populated HashSet
        }
    };
}

/// A thread's engine root (`arena_root()`, `state_root()`, …): a `&'static` to the value, built on first use and
/// leaked, kept in a stable `thread_local!` slot. Like the `#[thread_local]` static it replaces, it runs no destructor
/// at thread exit (`reset_thread_engine` frees the contents); the slot is `const`-initialized and needs no `Drop`, so
/// an access is one TLS load and a null test, and the `Ref` guards stay `'static` (issue #143).
macro_rules! thread_root {
  ($(#[$meta:meta])* $vis:vis fn $name:ident() -> $ty:ty = $init:expr_2021;) => {
    $(#[$meta])*
    #[inline(always)]
    $vis fn $name() -> &'static $ty {
      ::std::thread_local! {
        static SLOT: ::std::cell::Cell<Option<&'static $ty>> =
          const { ::std::cell::Cell::new(None) };
      }
      #[cold]
      #[inline(never)]
      fn init() -> &'static $ty {
        let root: &'static $ty = Box::leak(Box::new($init));
        // An initializer that reaches its own root would build a second value here and lose one.
        debug_assert!(SLOT.get().is_none(), "a thread root's initializer re-entered its own root");
        SLOT.set(Some(root));
        root
      }
      match SLOT.get() {
        Some(root) => root,
        None => init(),
      }
    }
  };
}

/// The handle of a `thread_static!` value: it derefs to this thread's value, so the call sites of a former
/// `#[thread_local]` static (`REPORT.borrow_mut()`, `*TOKEN_RELAX`) read as before (issue #143).
pub struct ThreadRoot<T: 'static>(pub fn() -> &'static T);

impl<T: 'static> std::ops::Deref for ThreadRoot<T> {
  type Target = T;
  #[inline(always)]
  fn deref(&self) -> &T { (self.0)() }
}

/// A per-thread static on stable Rust: built on first use and leaked, so, like the `#[thread_local]` attribute it
/// replaces, it runs no destructor at thread exit; the `thread_local!` slot is `const`-initialized and needs no `Drop`.
macro_rules! thread_static {
  ($(#[$meta:meta])* $vis:vis static $name:ident: $ty:ty = $init:expr_2021;) => {
    $(#[$meta])*
    $vis static $name: $crate::aux_macros::ThreadRoot<$ty> = $crate::aux_macros::ThreadRoot({
      #[inline(always)]
      fn root() -> &'static $ty {
        ::std::thread_local! {
          static SLOT: ::std::cell::Cell<Option<&'static $ty>> =
            const { ::std::cell::Cell::new(None) };
        }
        #[cold]
        #[inline(never)]
        fn init() -> &'static $ty {
          let root: &'static $ty = Box::leak(Box::new($init));
          // An initializer that reaches its own root would build a second value here and lose one.
          debug_assert!(SLOT.get().is_none(), "a thread root's initializer re-entered its own root");
          SLOT.set(Some(root));
          root
        }
        match SLOT.get() {
          Some(root) => root,
          None => init(),
        }
      }
      root
    });
  };
}
