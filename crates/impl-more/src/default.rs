/// Implements [`Default`] by calling `Self::new()`.
///
/// Declare type and const parameters before `in`. The macro adds no trait bounds.
///
/// # Examples
///
/// ```
/// struct Counter(u32);
///
/// impl Counter {
///     fn new() -> Self {
///         Self(1)
///     }
/// }
///
/// impl_more::impl_default_by_new!(Counter);
///
/// assert_eq!(Counter::default().0, 1);
/// ```
#[macro_export]
macro_rules! impl_default_by_new {
    (<$($rest:tt)+) => {
        $crate::__impl_more_parse_generics!(@parse impl_default_by_new [] [] $($rest)+);
    };

    (@impl [$($generic:tt)*] $this:ty $(,)?) => {
        impl<$($generic)*> ::core::default::Default for $this {
            fn default() -> Self {
                Self::new()
            }
        }
    };

    ($this:ty $(,)?) => {
        $crate::impl_default_by_new!(@impl [] $this);
    };
}
