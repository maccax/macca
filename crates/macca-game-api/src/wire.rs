//! Le passage des types d'une DLL à l'autre. Rust ne promet ni la forme de ses types ni sa façon d'appeler une fonction :
//! chaque type du contrat a donc une forme C, `Raw`, et les deux côtés s'en tiennent là.

use std::mem::MaybeUninit;

/// Un type `repr(C)` qui passe tel quel.
///
/// # Safety
/// Sa forme est la même des deux côtés, il se copie, et tous ses octets à zéro font une valeur valide.
pub unsafe trait Plain: Copy {}

/// Un type rendu par une fonction du contrat, ou donné par valeur.
///
/// # Safety
/// `Raw` a une forme C, dont tous les octets à zéro font une valeur valide (ce que rend un appel sans jeu ou interrompu).
pub unsafe trait Wire: Sized {
    type Raw: Copy;
    /// Ce qui doit être pareil des deux côtés, en un nombre : la fonction n'est pas branchée sinon.
    const SHAPE: u64;
    fn put(self) -> Self::Raw;
    /// # Safety
    /// `raw` vient de [`Wire::put`] ou n'a que des octets à zéro, et n'est pris qu'une fois.
    unsafe fn take(raw: Self::Raw) -> Self;
}

/// Un argument d'une fonction du contrat : une valeur, ou une référence le temps de l'appel.
///
/// # Safety
/// Comme [`Wire`].
pub unsafe trait Arg: Sized {
    type Raw: Copy;
    const SHAPE: u64;
    fn send(self) -> Self::Raw;
    /// # Safety
    /// `raw` vient de [`Arg::send`], et ce qu'il désigne vit jusqu'à la fin de l'appel.
    unsafe fn receive(raw: Self::Raw) -> Self;
}

/// Mélange deux formes.
pub const fn mix(a: u64, b: u64) -> u64 {
    (a.rotate_left(13) ^ b).wrapping_mul(0x0000_0100_0000_01b3)
}

pub const fn shape_of<T>(kind: u64) -> u64 {
    mix(mix(kind, size_of::<T>() as u64), align_of::<T>() as u64)
}

/// Ce qui passe tel quel : `plain!(Pose, Gait)`.
#[macro_export]
macro_rules! plain {
    ($($t:ty),* $(,)?) => { $(
        // SAFETY : repr(C) (ou un nombre), copié, et valide à zéro.
        unsafe impl $crate::wire::Plain for $t {}
        // SAFETY : il passe tel quel.
        unsafe impl $crate::wire::Wire for $t {
            type Raw = $t;
            const SHAPE: u64 = $crate::wire::shape_of::<$t>(1);
            fn put(self) -> $t {
                self
            }
            unsafe fn take(raw: $t) -> $t {
                raw
            }
        }
        // SAFETY : de même.
        unsafe impl $crate::wire::Arg for $t {
            type Raw = $t;
            const SHAPE: u64 = $crate::wire::shape_of::<$t>(1);
            fn send(self) -> $t {
                self
            }
            unsafe fn receive(raw: $t) -> $t {
                raw
            }
        }
    )* };
}

plain!((), bool, u8, i8, u16, i16, u32, i32, u64, i64, usize, f32, f64);

// SAFETY : des valeurs Plain l'une après l'autre.
unsafe impl<T: Plain, const N: usize> Plain for [T; N] {}

// SAFETY : des valeurs Plain, dans un type qui les contient.
unsafe impl<T: Plain, const N: usize> Wire for [T; N] {
    type Raw = Array<T, N>;
    const SHAPE: u64 = shape_of::<[T; N]>(1);
    fn put(self) -> Array<T, N> {
        Array(self)
    }
    unsafe fn take(raw: Array<T, N>) -> [T; N] {
        raw.0
    }
}

// SAFETY : comme ci-dessus.
unsafe impl<T: Plain, const N: usize> Arg for [T; N] {
    type Raw = Array<T, N>;
    const SHAPE: u64 = shape_of::<[T; N]>(1);
    fn send(self) -> Array<T, N> {
        Array(self)
    }
    unsafe fn receive(raw: Array<T, N>) -> [T; N] {
        raw.0
    }
}

/// Un tableau par valeur : en C, seul un type qui le contient se donne ou se rend ainsi.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Array<T, const N: usize>([T; N]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe<T: Copy> {
    some: u8,
    value: MaybeUninit<T>,
}

// SAFETY : zéro fait `None`.
unsafe impl<T: Wire> Wire for Option<T> {
    type Raw = Maybe<T::Raw>;
    const SHAPE: u64 = mix(2, T::SHAPE);
    fn put(self) -> Self::Raw {
        match self {
            Some(v) => Maybe { some: 1, value: MaybeUninit::new(v.put()) },
            None => Maybe { some: 0, value: MaybeUninit::uninit() },
        }
    }
    unsafe fn take(raw: Self::Raw) -> Option<T> {
        // SAFETY : la valeur est là quand `some` le dit.
        (raw.some != 0).then(|| unsafe { T::take(raw.value.assume_init()) })
    }
}

// SAFETY : comme ci-dessus.
unsafe impl<T: Arg> Arg for Option<T> {
    type Raw = Maybe<T::Raw>;
    const SHAPE: u64 = mix(2, T::SHAPE);
    fn send(self) -> Self::Raw {
        match self {
            Some(v) => Maybe { some: 1, value: MaybeUninit::new(v.send()) },
            None => Maybe { some: 0, value: MaybeUninit::uninit() },
        }
    }
    unsafe fn receive(raw: Self::Raw) -> Option<T> {
        // SAFETY : la valeur est là quand `some` le dit.
        (raw.some != 0).then(|| unsafe { T::receive(raw.value.assume_init()) })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Either<T: Copy, E: Copy> {
    ok: u8,
    value: MaybeUninit<T>,
    error: MaybeUninit<E>,
}

// SAFETY : zéro fait une erreur à zéro.
unsafe impl<T: Wire, E: Wire> Wire for Result<T, E> {
    type Raw = Either<T::Raw, E::Raw>;
    const SHAPE: u64 = mix(mix(3, T::SHAPE), E::SHAPE);
    fn put(self) -> Self::Raw {
        match self {
            Ok(v) => Either { ok: 1, value: MaybeUninit::new(v.put()), error: MaybeUninit::uninit() },
            Err(e) => Either { ok: 0, value: MaybeUninit::uninit(), error: MaybeUninit::new(e.put()) },
        }
    }
    unsafe fn take(raw: Self::Raw) -> Result<T, E> {
        // SAFETY : l'un ou l'autre est là, `ok` dit lequel.
        unsafe { if raw.ok != 0 { Ok(T::take(raw.value.assume_init())) } else { Err(E::take(raw.error.assume_init())) } }
    }
}

macro_rules! tuples {
    ($($raw:ident($($t:ident $n:tt),*);)*) => { $(
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct $raw<$($t),*>($($t),*);

        // SAFETY : par la forme de chacun.
        unsafe impl<$($t: Wire),*> Wire for ($($t,)*) {
            type Raw = $raw<$($t::Raw),*>;
            const SHAPE: u64 = { let shape = 4; $(let shape = mix(shape, $t::SHAPE);)* shape };
            fn put(self) -> Self::Raw {
                $raw($(self.$n.put()),*)
            }
            unsafe fn take(raw: Self::Raw) -> Self {
                // SAFETY : la promesse de l'appelant, pour chacun.
                unsafe { ($($t::take(raw.$n),)*) }
            }
        }
    )* };
}

tuples! {
    Two(A 0, B 1);
    Three(A 0, B 1, C 2);
    Four(A 0, B 1, C 2, D 3);
}

/// Une suite d'octets ou de valeurs, prêtée.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Slice<T> {
    at: *const T,
    len: usize,
}

impl<T> Slice<T> {
    fn of(s: &[T]) -> Slice<T> {
        Slice { at: s.as_ptr(), len: s.len() }
    }

    /// # Safety
    /// Ce qu'elle désigne vit aussi longtemps que `'a`.
    unsafe fn get<'a>(self) -> &'a [T] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY : la promesse de l'appelant.
        unsafe { std::slice::from_raw_parts(self.at, self.len) }
    }
}

// SAFETY : l'adresse d'une valeur Plain, le temps de l'appel.
unsafe impl<T: Plain> Arg for &T {
    type Raw = *const T;
    const SHAPE: u64 = mix(5, shape_of::<T>(1));
    fn send(self) -> *const T {
        self
    }
    unsafe fn receive(raw: *const T) -> Self {
        // SAFETY : la promesse de l'appelant.
        unsafe { &*raw }
    }
}

// SAFETY : comme ci-dessus.
unsafe impl<T: Plain> Arg for &[T] {
    type Raw = Slice<T>;
    const SHAPE: u64 = mix(6, shape_of::<T>(1));
    fn send(self) -> Slice<T> {
        Slice::of(self)
    }
    unsafe fn receive(raw: Slice<T>) -> Self {
        // SAFETY : la promesse de l'appelant.
        unsafe { raw.get() }
    }
}

// SAFETY : comme ci-dessus ; l'UTF-8 vient d'un `&str`.
unsafe impl Arg for &str {
    type Raw = Slice<u8>;
    const SHAPE: u64 = 7;
    fn send(self) -> Slice<u8> {
        Slice::of(self.as_bytes())
    }
    unsafe fn receive(raw: Slice<u8>) -> Self {
        // SAFETY : la promesse de l'appelant.
        unsafe { std::str::from_utf8_unchecked(raw.get()) }
    }
}

// SAFETY : un texte écrit dans la DLL, qui n'est jamais déchargée.
unsafe impl Wire for &'static str {
    type Raw = Slice<u8>;
    const SHAPE: u64 = 7;
    fn put(self) -> Slice<u8> {
        Slice::of(self.as_bytes())
    }
    unsafe fn take(raw: Slice<u8>) -> Self {
        // SAFETY : la promesse de l'appelant.
        unsafe { std::str::from_utf8_unchecked(raw.get()) }
    }
}

/// Une liste rendue, avec de quoi la libérer du côté qui l'a faite.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct List<T> {
    at: *mut T,
    len: usize,
    room: usize,
    free: Option<unsafe extern "C" fn(*mut T, usize)>,
}

unsafe extern "C" fn free_list<T>(at: *mut T, room: usize) {
    // SAFETY : la liste que `put` a lâchée ; ses valeurs se copient, rien d'autre n'est à libérer.
    drop(unsafe { Vec::from_raw_parts(at, 0, room) });
}

// SAFETY : zéro fait une liste vide.
unsafe impl<T: Wire> Wire for Vec<T> {
    type Raw = List<T::Raw>;
    const SHAPE: u64 = mix(8, T::SHAPE);
    fn put(self) -> Self::Raw {
        let mut v = std::mem::ManuallyDrop::new(self.into_iter().map(Wire::put).collect::<Vec<_>>());
        List { at: v.as_mut_ptr(), len: v.len(), room: v.capacity(), free: Some(free_list::<T::Raw>) }
    }
    unsafe fn take(raw: Self::Raw) -> Vec<T> {
        let Some(free) = raw.free else { return Vec::new() };
        // SAFETY : la liste lâchée par `put`, prise une fois, puis rendue à celui qui l'a faite.
        unsafe {
            let mine = std::slice::from_raw_parts(raw.at, raw.len).iter().map(|&v| T::take(v)).collect();
            free(raw.at, raw.room);
            mine
        }
    }
}

// SAFETY : ses octets.
unsafe impl Wire for String {
    type Raw = List<u8>;
    const SHAPE: u64 = 9;
    fn put(self) -> List<u8> {
        self.into_bytes().put()
    }
    unsafe fn take(raw: List<u8>) -> String {
        // SAFETY : la promesse de l'appelant.
        String::from_utf8(unsafe { Vec::take(raw) }).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn back<T: Wire>(v: T) -> T {
        // SAFETY : pris une fois, juste après.
        unsafe { T::take(v.put()) }
    }

    fn zeroed<T: Wire>() -> T {
        // SAFETY : la promesse de `Wire`.
        unsafe { T::take(std::mem::zeroed()) }
    }

    #[test]
    fn everything_comes_back() {
        assert_eq!(back(Some([1.0f32, 2.0, 3.0])), Some([1.0, 2.0, 3.0]));
        assert_eq!(back(Some(None::<u8>)), Some(None));
        assert_eq!(back(vec![(1u32, 2u32), (3, 4)]), [(1, 2), (3, 4)]);
        assert_eq!(back((vec![Some(7u64)], "é".to_owned(), "fin", true)), (vec![Some(7)], "é".to_owned(), "fin", true));
        assert_eq!(back(Ok::<u32, &'static str>(5)), Ok(5));
        assert_eq!(back(Err::<u32, &'static str>("non")), Err("non"));
        assert_eq!(back(Vec::<String>::new()), Vec::<String>::new());
    }

    #[test]
    fn nothing_is_a_value() {
        assert_eq!(zeroed::<Option<[f32; 3]>>(), None);
        assert_eq!(zeroed::<Vec<(u32, u32)>>(), []);
        assert_eq!(zeroed::<Result<u32, &'static str>>(), Err(""));
        assert_eq!(zeroed::<String>(), "");
    }

    #[test]
    fn arguments_are_lent() {
        // SAFETY : ce qui est prêté vit jusqu'à la fin du test.
        unsafe {
            assert_eq!(<&[u32]>::receive([1u32, 2].as_slice().send()), [1, 2]);
            assert_eq!(<&[u32]>::receive([].as_slice().send()), [] as [u32; 0]);
            assert_eq!(<&str>::receive("os".send()), "os");
            assert_eq!(<&[u32; 2]>::receive((&[3u32, 4]).send()), &[3, 4]);
            assert_eq!(Option::<[f32; 3]>::receive(Some([0.5; 3]).send()), Some([0.5; 3]));
        }
    }

    #[test]
    fn shapes_tell_types_apart() {
        let all = [<Option<u32> as Wire>::SHAPE, <u32 as Wire>::SHAPE, <[u32; 3] as Wire>::SHAPE, <Vec<u32> as Wire>::SHAPE, <(u32, u32) as Wire>::SHAPE, <(u32, u64) as Wire>::SHAPE, <&u32 as Arg>::SHAPE];
        for (i, a) in all.iter().enumerate() {
            assert!(all[i + 1..].iter().all(|b| a != b), "{i}");
        }
    }
}
