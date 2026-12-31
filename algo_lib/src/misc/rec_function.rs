// Copied from https://github.com/EgorKulikov/rust_algo/blob/master/algo_lib/src/misc/recursive_function.rs

use std::cell::UnsafeCell;
use std::marker::PhantomData;
use std::mem::{needs_drop, ManuallyDrop, MaybeUninit};
use std::ops::{Deref, DerefMut};
use std::ptr;

/// Builds a reusable recursive closure with zero to nine arguments.
///
/// Declare `let mut dfs = Rec(|dfs, (v, p)| { ... });` and call it as
/// `dfs(v, p)` both inside and outside the body. The tuple pattern tells
/// Rust the argument count. Use `|f, ()|` for no arguments and `|f, (x,)|`
/// for one. Mutable captures stay borrowed until the last call.
///
/// **Warning:** this contest helper cannot enforce Rust's borrowing rules
/// across calls. Pass a closure borrowing its captures, never a `move` closure
/// or `&mut closure`. Finish conflicting borrows before recursing. For example,
/// holding a map entry while a child modifies the map can cause undefined behavior.
#[allow(non_snake_case)]
pub fn Rec<'a, Args, Output, F>(body: F) -> ManuallyDrop<impl DerefMut<Target = Args::Callback<'a>>>
where
    Args: private::RecArgs<Output>,
    F: FnMut(&mut Args::Callback<'_>, Args) -> Output + 'a,
{
    // Reject owned containers. This cannot detect every by-value capture.
    assert!(
        !needs_drop::<F>(),
        "recursive closures must borrow their captures"
    );
    // The wrapper only stores F. Without ManuallyDrop, the opaque return
    // type would keep captures borrowed until the end of the scope.
    ManuallyDrop::new(Args::wrap(body))
}

mod private {
    use std::ops::DerefMut;

    pub trait RecArgs<Output>: Sized {
        type Callback<'a>: ?Sized;

        fn wrap<'a, F>(body: F) -> impl DerefMut<Target = Self::Callback<'a>>
        where
            F: FnMut(&mut Self::Callback<'_>, Self) -> Output + 'a;
    }
}

// Expose the call signature for this tuple without boxing the closure.
struct Wrapped<'a, Args, Output, F>(F, PhantomData<fn(&'a (), Args) -> Output>);

macro_rules! recursive_function {
    ($name: ident, $trait: ident, ($($type: ident $arg: ident,)*)) => {
        pub trait $trait<$($type, )*Output> {
            fn call(&mut self, $($arg: $type,)*) -> Output;
        }

        impl<'a, F, $($type,)* Output> Deref for Wrapped<'a, ($($type,)*), Output, F>
        where
            F: FnMut($($type),*) -> Output + 'a,
        {
            type Target = dyn FnMut($($type),*) -> Output + 'a;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl<'a, F, $($type,)* Output> DerefMut for Wrapped<'a, ($($type,)*), Output, F>
        where
            F: FnMut($($type),*) -> Output + 'a,
        {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }

        impl<$($type,)* Output> private::RecArgs<Output> for ($($type,)*) {
            type Callback<'a> = dyn FnMut($($type),*) -> Output + 'a;

            fn wrap<'a, F>(mut body: F) -> impl DerefMut<Target = Self::Callback<'a>>
            where
                F: FnMut(&mut Self::Callback<'_>, Self) -> Output + 'a,
            {
                // Keep run as the recursive function so LLVM can inline the
                // callback into it and turn eligible tail calls into loops.
                #[inline(never)]
                fn run<F, $($type,)* Output>(body: &mut F, $($arg: $type,)*) -> Output
                where
                    F: FnMut(&mut dyn FnMut($($type),*) -> Output, ($($type,)*)) -> Output,
                {
                    // Each FnMut receiver needs a distinct stack slot. Keep the copy
                    // in place and never drop it. This relies on the unchecked
                    // capture and aliasing assumptions documented on Rec.
                    let mut frame = MaybeUninit::<F>::uninit();
                    let f = unsafe {
                        ptr::copy_nonoverlapping(body, frame.as_mut_ptr(), 1);
                        frame.assume_init_mut()
                    };
                    f(&mut |$($arg),*| run(body, $($arg,)*), ($($arg,)*))
                }

                Wrapped::<Self, Output, _>(move |$($arg),*| run(&mut body, $($arg,)*), PhantomData)
            }
        }

        pub struct $name<F, $($type, )*Output>
        where
            F: FnMut(&mut dyn $trait<$($type, )*Output>, $($type, )*) -> Output,
        {
            f: UnsafeCell<F>,
            $($arg: PhantomData<$type>,
            )*
            phantom_output: PhantomData<Output>,
        }

        impl<F, $($type, )*Output> $name<F, $($type, )*Output>
        where
            F: FnMut(&mut dyn $trait<$($type, )*Output>, $($type, )*) -> Output,
        {
            pub fn new(f: F) -> Self {
                Self {
                    f : f.into(),
                    $($arg: Default::default(),
                    )*
                    phantom_output: Default::default(),
                }
            }
        }

        impl<F, $($type, )*Output> $trait<$($type, )*Output> for $name<F, $($type, )*Output>
        where
            F: FnMut(&mut dyn $trait<$($type, )*Output>, $($type, )*) -> Output,
        {
            fn call(&mut self, $($arg: $type,)*) -> Output {
                let ptr = self.f.get();
                unsafe { (*ptr)(self, $($arg, )*) }
            }
        }
    }
}

recursive_function!(RecursiveFunction0, Callable0, ());
recursive_function!(RecursiveFunction, Callable, (Arg arg,));
recursive_function!(RecursiveFunction2, Callable2, (Arg1 arg1, Arg2 arg2,));
recursive_function!(RecursiveFunction3, Callable3, (Arg1 arg1, Arg2 arg2, Arg3 arg3,));
recursive_function!(RecursiveFunction4, Callable4, (Arg1 arg1, Arg2 arg2, Arg3 arg3, Arg4 arg4,));
recursive_function!(RecursiveFunction5, Callable5, (Arg1 arg1, Arg2 arg2, Arg3 arg3, Arg4 arg4, Arg5 arg5,));
recursive_function!(RecursiveFunction6, Callable6, (Arg1 arg1, Arg2 arg2, Arg3 arg3, Arg4 arg4, Arg5 arg5, Arg6 arg6,));
recursive_function!(RecursiveFunction7, Callable7, (Arg1 arg1, Arg2 arg2, Arg3 arg3, Arg4 arg4, Arg5 arg5, Arg6 arg6, Arg7 arg7,));
recursive_function!(RecursiveFunction8, Callable8, (Arg1 arg1, Arg2 arg2, Arg3 arg3, Arg4 arg4, Arg5 arg5, Arg6 arg6, Arg7 arg7, Arg8 arg8,));
recursive_function!(RecursiveFunction9, Callable9, (Arg1 arg1, Arg2 arg2, Arg3 arg3, Arg4 arg4, Arg5 arg5, Arg6 arg6, Arg7 arg7, Arg8 arg8, Arg9 arg9,));
