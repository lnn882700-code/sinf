// Take a look at the license at the top of the repository in the LICENSE file.

cfg_select! {
    all(
        feature = "multithread",
        not(feature = "unknown-ci"),
        not(all(target_os = "macos", feature = "apple-sandbox")),
    ) => {
        /// Converts the value into a parallel iterator when the `multithread` feature is enabled.
        /// Uses the `rayon::iter::IntoParallelIterator` trait.
        #[cfg(all(
            feature = "multithread",
            not(feature = "unknown-ci"),
            not(all(target_os = "macos", feature = "apple-sandbox")),
        ))]
        #[allow(dead_code)]
        pub(crate) fn into_iter<T>(val: T) -> T::Iter
        where
            T: rayon::iter::IntoParallelIterator,
        {
            val.into_par_iter()
        }

    }
    _ => {
        /// Converts the value into a sequential iterator when the `multithread` feature is
        /// disabled. Uses the `std::iter::IntoIterator` trait.
        #[allow(dead_code)]
        pub(crate) fn into_iter<T>(val: T) -> T::IntoIter
        where
            T: IntoIterator,
        {
            val.into_iter()
        }

        // In the multithreaded `into_iter_mut` above, the `&mut` on the argument indicates that
        // the parallel iterator is an exclusive reference. In the non-multithreaded case, the
        // `&mut` is already part of `T`; specifying it again would make the argument
        // `&mut &mut T`.

    }
}
