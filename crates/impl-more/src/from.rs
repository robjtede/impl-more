/// Implement [`From`] for a struct.
///
/// Declare type and const parameters before `in`.
///
/// # Examples
/// With a newtype struct:
/// ```
/// use impl_more::impl_from;
///
/// struct Foo(String);
/// impl_from!(String => Foo);
///
/// let foo = Foo::from("bar".to_owned());
/// ```
///
/// With a named field struct with type parameters:
/// ```
/// use std::rc::Rc;
/// use impl_more::impl_from;
///
/// struct Foo<T> { inner: Rc<T> }
/// impl_from!(<T> in Rc<T> => Foo<T> : inner);
///
/// let foo = Foo::from(Rc::new("bar".to_owned()));
/// ```
///
/// With type and const parameters:
/// ```
/// struct Array<T, const N: usize>([T; N]);
/// impl_more::impl_from!(<T, const N: usize> in [T; N] => Array<T, N>);
///
/// let value = Array::from([1, 2, 3]);
/// assert_eq!(value.0, [1, 2, 3]);
/// ```
///
/// Append `in Wrapper` after the destination type or field name to call
/// `Wrapper::new(input)`. Use a type in scope or a qualified path.
/// ```
/// struct Message(Box<String>);
/// impl_more::impl_from!(String => Message in Box);
///
/// assert_eq!(*Message::from(String::from("hello")).0, "hello");
///
/// struct Batch<T, const N: usize> { items: Box<[T; N]> }
/// impl_more::impl_from!(<T, const N: usize> in [T; N] => Batch<T, N> : items in Box);
///
/// assert_eq!(*Batch::from([1, 2, 3]).items, [1, 2, 3]);
/// ```
///
/// The wrapper can also be a user-defined type:
/// ```
/// struct Label(String);
///
/// impl Label {
///     fn new(input: &str) -> Self {
///         Self(input.to_owned())
///     }
/// }
///
/// struct Message { label: Label }
/// impl_more::impl_from!(&str => Message : label in Label);
///
/// assert_eq!(Message::from("hello").label.0, "hello");
/// ```
#[macro_export]
macro_rules! impl_from {
    (<$($generic:ident),+> in $($rest:tt)+) => {
        $crate::impl_from!(@impl [$($generic),+] $($rest)+);
    };

    (<const $($rest:tt)+) => {
        $crate::__impl_more_parse_generics!(@parse impl_from [] [] const $($rest)+);
    };

    (<$generic:ident, $($rest:tt)+) => {
        $crate::__impl_more_parse_generics!(@parse impl_from [] [] $generic, $($rest)+);
    };

    (@impl [$($generic:tt)*] $from:ty => $this:ty $(,)?) => {
        impl <$($generic)*> ::core::convert::From<$from> for $this {
            fn from(from: $from) -> Self {
                Self(from)
            }
        }
    };

    (@impl [$($generic:tt)*] $from:ty => $this:ty : $field:ident in $($wrapper:tt)+) => {
        $crate::impl_from!(@wrap [$($generic)*] $from => $this : $field in $($wrapper)+);
    };

    (@impl [$($generic:tt)*] $from:ty => $this:ty : $field:ident $(,)?) => {
        impl <$($generic)*> ::core::convert::From<$from> for $this {
            fn from(from: $from) -> Self {
                Self { $field: from }
            }
        }
    };

    // A type fragment cannot be followed by `in`. Collect the tuple struct type first.
    (@impl [$($generic:tt)*] $from:ty => $($target:tt)+) => {
        $crate::impl_from!(@tuple [$($generic)*] [$from] [] $($target)+);
    };

    (@tuple [$($generic:tt)*] [$from:ty] [$($this:tt)+] in $($wrapper:tt)+) => {
        $crate::impl_from!(@wrap [$($generic)*] $from => $($this)+ : 0 in $($wrapper)+);
    };

    (@tuple [$($generic:tt)*] [$from:ty] [$($this:tt)*] $next:tt $($rest:tt)+) => {
        $crate::impl_from!(@tuple [$($generic)*] [$from] [$($this)* $next] $($rest)+);
    };

    (@wrap [$($generic:tt)*] $from:ty => $this:ty : $field:tt in $($wrapper:tt)+) => {
        impl <$($generic)*> ::core::convert::From<$from> for $this {
            fn from(value: $from) -> Self {
                Self { $field: $crate::impl_from!(@new value; $($wrapper)+) }
            }
        }
    };

    // Use expression paths so Rust can infer generic arguments in calls such as Box::new.
    (@new $value:ident; $($segment:ident)::+ $(,)?) => { $($segment)::+::new($value) };
    (@new $value:ident; ::$($segment:ident)::+ $(,)?) => { ::$($segment)::+::new($value) };
    (@new $value:ident; $wrapper:ty $(,)?) => { <$wrapper>::new($value) };

    ($from:ty => $($target:tt)+) => {
        $crate::impl_from!(@impl [] $from => $($target)+);
    };
}

/// Implement [`From`] for a primitive.
///
/// # Examples
/// With a newtype struct:
/// ```
/// use impl_more::impl_from_for_primitive;
///
/// struct Checked(bool);
/// impl_from_for_primitive!(Checked => bool);
///
/// let foo = bool::from(Checked(true));
/// ```
#[macro_export]
macro_rules! impl_from_for_primitive {
    ($from:ty => $this:ty $(,)?) => {
        impl ::core::convert::From<$from> for $this {
            fn from(from: $from) -> $this {
                <$this as ::core::convert::From<_>>::from(from.0)
            }
        }
    };
}

/// Implement [`From`] and [`Into`] for a newtype struct.
///
/// # Examples
///
/// ```
/// use impl_more::impl_newtype_from_into;
///
/// struct Checked(bool);
/// impl_newtype_from_into!(Checked [<=>] bool);
///
/// let foo = Checked::from(true);
/// assert_eq!(foo.0, true);
///
/// let foo = bool::from(Checked(false));
/// assert_eq!(foo, false);
/// ```
#[macro_export]
macro_rules! impl_newtype_from_into {
    ($newtype:ty [<=>] $inner:ty $(,)?) => {
        impl ::core::convert::From<$inner> for $newtype {
            fn from(from: $inner) -> $newtype {
                Self(from)
            }
        }

        impl ::core::convert::From<$newtype> for $inner {
            fn from(from: $newtype) -> $inner {
                from.0
            }
        }
    };
}

/// Implement [`Into`] for a struct.
///
/// Declare type and const parameters before `in`.
///
/// # Examples
/// With a newtype struct:
/// ```
/// use impl_more::impl_into;
///
/// struct Foo(String);
///
/// impl_into!(Foo => String);
///
/// let foo = Foo("bar".to_owned());
/// let foo_str: String = foo.into();
/// ```
///
/// With a named field struct with type parameters:
/// ```
/// use std::rc::Rc;
/// use impl_more::impl_into;
///
/// struct Foo<T> { inner: Rc<T> }
/// impl_into!(<T> in Foo<T> => Rc<T> : inner);
///
/// let foo = Foo { inner: Rc::new("bar".to_owned()) };
/// let _: Rc<String> = foo.into();
/// ```
#[macro_export]
macro_rules! impl_into {
    (<$($generic:ident),+> in $($rest:tt)+) => {
        $crate::impl_into!(@impl [$($generic),+] $($rest)+);
    };

    (<const $($rest:tt)+) => {
        $crate::__impl_more_parse_generics!(@parse impl_into [] [] const $($rest)+);
    };

    (<$generic:ident, $($rest:tt)+) => {
        $crate::__impl_more_parse_generics!(@parse impl_into [] [] $generic, $($rest)+);
    };

    (@impl [$($generic:tt)+] $this:ty => $inner:ty : $field:ident) => {
        impl <$($generic)+> ::core::convert::Into<$inner> for $this {
            fn into(self) -> $inner {
                self.$field
            }
        }
    };

    (@impl [$($generic:tt)+] $this:ty => $inner:ty) => {
        impl <$($generic)+> ::core::convert::Into<$inner> for $this {
            fn into(self) -> $inner {
                self.0
            }
        }
    };

    ($this:ty => $inner:ty) => {
        impl ::core::convert::Into<$inner> for $this {
            fn into(self) -> $inner {
                self.0
            }
        }
    };

    ($this:ty => $inner:ty : $field:ident) => {
        impl ::core::convert::Into<$inner> for $this {
            fn into(self) -> $inner {
                self.$field
            }
        }
    };
}

#[cfg(test)]
mod tests {
    #![allow(clippy::from_over_into)]

    use alloc::rc::Rc;

    #[test]
    fn reference_counted_fields() {
        struct Local {
            rc: Rc<u32>,
        }
        impl_from!(u32 => Local : rc in Rc);
        impl_from!(Rc<u32> => Local : rc);

        struct Shared(alloc::sync::Arc<u32>);
        impl_from!(u32 => Shared in alloc::sync::Arc);

        struct Named {
            arc: u32,
        }
        impl_from!(u32 => Named : arc);

        let local = Local::from(42).rc;
        assert_eq!(*local, 42);
        assert!(Rc::ptr_eq(&local, &Local::from(local.clone()).rc));
        assert_eq!(*Shared::from(7).0, 7);
        assert_eq!(Named::from(9).arc, 9);
    }

    #[test]
    fn newtype() {
        struct Foo(usize);
        impl_from!(usize => Foo);
        impl_into!(Foo => usize);

        static_assertions::assert_impl_all!(Foo: From<usize>, Into<usize>);

        let foo = Foo::from(42);
        assert_eq!(foo.0, 42);
    }

    #[test]
    fn newtype_primitive() {
        struct Foo(usize);
        impl_from!(usize => Foo);
        impl_from_for_primitive!(Foo => usize);

        static_assertions::assert_impl_all!(Foo: From<usize>);
        static_assertions::assert_impl_all!(usize: From<Foo>);

        let foo = Foo::from(42);
        assert_eq!(foo.0, 42);
    }

    #[test]
    fn newtype_generic() {
        struct Foo<T>(Rc<T>);
        impl_from!(<T> in Rc<T> => Foo<T>);
        impl_into!(<T> in Foo<T> => Rc<T>);

        let foo = Foo::from(Rc::new(42_usize));
        assert_eq!(*foo.0, 42);
    }

    #[test]
    fn named_field() {
        struct Foo {
            inner: usize,
        }
        impl_from!(usize => Foo : inner);
        impl_into!(Foo => usize : inner);

        static_assertions::assert_impl_all!(Foo: From<usize>, Into<usize>);

        let foo = Foo::from(42);
        assert_eq!(foo.inner, 42);

        struct MultiFoo {
            small: u8,
            big: u64,
        }
        impl_into!(MultiFoo => u8 : small);
        impl_into!(MultiFoo => u64 : big);

        static_assertions::assert_impl_all!(MultiFoo: Into<u8>, Into<u64>);

        let foo = MultiFoo { small: 4, big: 42 };
        assert_eq!(foo.small, 4);
        assert_eq!(foo.big, 42);
    }

    #[test]
    fn named_field_generic() {
        struct Foo<T> {
            inner: Rc<T>,
        }
        impl_from!(<T> in Rc<T> => Foo<T> : inner);
        impl_into!(<T> in Foo<T> => Rc<T> : inner);

        let foo = Foo::from(Rc::new(42_usize));
        assert_eq!(*foo.inner, 42);
    }
}
