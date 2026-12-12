use core::slice;
use std::fmt::Debug;
use std::hash::{Hash, Hasher};
use std::hint::unreachable_unchecked;
use std::marker::PhantomData;
use std::mem::{self, MaybeUninit};
use std::ops::{Deref, DerefMut};

use crate::BitEq;

#[repr(C)]
pub struct StackVec<const N: usize, T> {
    buf: RawVec<N, T>,
    len: usize,
}

impl<const N: usize, T: Debug> Debug for StackVec<N, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<const N: usize, T> StackVec<N, T> {
    pub fn new() -> Self {
        Self {
            buf: RawVec::new(),
            len: 0,
        }
    }

    pub fn iter(&self) -> StackVecIter<'_, T> {
        StackVecIter {
            start: self.buf.as_ptr(),
            end: unsafe { self.buf.as_ptr().add(self.len) },
            marker: PhantomData,
        }
    }

    pub fn last_mut(&mut self) -> Option<&mut T> {
        if self.len == 0 {
            return None;
        }
        Some(unsafe { MaybeUninit::assume_init_mut(&mut self.buf[self.len - 1]) })
    }

    pub fn push(&mut self, elem: T) {
        if self.len == N {
            panic!("Can't push past max capicity")
        }
        self.buf[self.len].write(elem);
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        let elem = mem::replace(&mut self.buf[self.len], MaybeUninit::uninit());
        Some(unsafe { elem.assume_init() })
    }
}

impl<const N: usize, T> Default for StackVec<N, T> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct StackVecIter<'a, T: 'a> {
    start: *const MaybeUninit<T>,
    end: *const MaybeUninit<T>,
    marker: PhantomData<&'a T>,
}

impl<T> Iterator for StackVecIter<'_, T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.start == self.end {
            return None;
        }
        let ret = unsafe { self.start.read().assume_init() };
        self.start = unsafe { self.start.add(1) };
        Some(ret)
    }
}

impl<const N: usize, T> From<Vec<T>> for StackVec<N, T> {
    fn from(vec: Vec<T>) -> Self {
        assert!(vec.len() <= N);
        let len = vec.len();
        let mut buf = RawVec::new();
        for (i, elem) in vec.into_iter().enumerate() {
            buf[i].write(elem);
        }
        Self { buf, len }
    }
}

impl<const N: usize, T: Clone> Clone for StackVec<N, T> {
    fn clone(&self) -> Self {
        let mut buf = RawVec::new();
        for (i, elem) in self.iter().enumerate() {
            buf[i].write(elem.clone());
        }
        Self { buf, len: self.len }
    }
}

impl<const N: usize, T> DerefMut for StackVec<N, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { slice::from_raw_parts_mut(self.buf.as_mut_ptr() as *mut T, self.len) }
    }
}

impl<const N: usize, T> Deref for StackVec<N, T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        unsafe { slice::from_raw_parts(self.buf.as_ptr() as *const T, self.len) }
    }
}

impl<const N: usize, T: PartialEq> PartialEq for StackVec<N, T> {
    fn eq(&self, other: &Self) -> bool {
        self[..] == other[..]
    }
}

impl<const N: usize, T: Eq> Eq for StackVec<N, T> {}

impl<const N: usize, T: Hash + BitEq> Hash for StackVec<N, T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        unsafe { self.buf.hash_with_len(state, self.len) };
    }
}

impl<const N: usize, T: BitEq> StackVec<N, T> {
    pub fn biteq(&self, other: &Self) -> bool {
        if self.len() != other.len() {
            return false;
        }
        //// SAFETY: values up to len are always init for both and they are equal
        unsafe { self.buf.biteq(&other.buf, self.len()) }
    }
}

#[repr(align(8))]
pub struct RawVec<const N: usize, T>([MaybeUninit<T>; N]);

impl<const N: usize, T> RawVec<N, T> {
    pub fn new() -> Self {
        Self([const { MaybeUninit::uninit() }; N])
    }
}

impl<const N: usize, T> Default for RawVec<N, T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<const N: usize, T> DerefMut for RawVec<N, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<const N: usize, T> Deref for RawVec<N, T> {
    type Target = [MaybeUninit<T>; N];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<const N: usize, T> RawVec<N, T> {
    pub fn iter(&self, len: usize) -> StackVecIter<'_, T> {
        StackVecIter {
            start: self.0.as_ptr(),
            end: unsafe { self.0.as_ptr().add(len) },
            marker: PhantomData,
        }
    }

    #[allow(unused)]
    fn clone_len(&self, len: usize) -> Self
    where
        T: Clone,
    {
        let mut buf: RawVec<N, T> = RawVec::new();
        for (i, elem) in self.iter(len).enumerate() {
            buf[i].write(elem);
        }
        buf
    }
}

impl<const N: usize, T: BitEq> RawVec<N, T> {
    /// # Safety
    /// self[0..len] are not uninit
    /// other[0..len] are not uninit
    pub unsafe fn biteq(&self, other: &Self, len: usize) -> bool {
        let full_len: usize = size_of::<T>() * len;
        for i in 0..full_len / 4 {
            unsafe {
                let a = (self.0.as_ptr() as *const u8).add(4 * i).cast_array::<4>();
                let b = (other.0.as_ptr() as *const u8).add(4 * i).cast_array::<4>();
                #[allow(unnecessary_transmutes)]
                let a = mem::transmute::<[u8; 4], u32>(a.read());
                #[allow(unnecessary_transmutes)]
                let b = mem::transmute::<[u8; 4], u32>(b.read());
                if a != b {
                    return false;
                }
            }
        }
        unsafe {
            let a = slice::from_raw_parts(
                self.0.as_ptr().add(4 * (full_len / 4)) as *const u8,
                full_len % 4,
            );
            let b = slice::from_raw_parts(
                other.0.as_ptr().add(4 * full_len) as *const u8,
                full_len % 4,
            );
            a == b
        }
    }
}

impl<const N: usize, T: BitEq> RawVec<N, T> {
    /// # Safety
    /// self[0..len] are not uninit
    pub unsafe fn hash_with_len<H: Hasher>(&self, state: &mut H, len: usize) {
        let full_len: usize = size_of::<T>() * len;
        for i in 0..full_len / 4 {
            unsafe {
                let elem_ptr = (self.0.as_ptr() as *const u8).add(4 * i).cast_array::<4>();
                #[allow(unnecessary_transmutes)]
                let elem = mem::transmute::<[u8; 4], u32>(elem_ptr.read());
                state.write_u32(elem);
            }
        }
        match full_len % 4 {
            0 => (),
            1 => unsafe {
                let elem_ptr = (self.0.as_ptr() as *const u8)
                    .add(4 * (full_len / 4))
                    .cast_array::<1>();
                #[allow(unnecessary_transmutes)]
                let elem = mem::transmute::<[u8; 1], u8>(elem_ptr.read());
                state.write_u8(elem);
            },
            2 => unsafe {
                let elem_ptr = (self.0.as_ptr() as *const u8)
                    .add(4 * (full_len / 4))
                    .cast_array::<2>();
                #[allow(unnecessary_transmutes)]
                let elem = mem::transmute::<[u8; 2], u16>(elem_ptr.read());
                state.write_u16(elem);
            },
            3 => unsafe {
                let elem_ptr = (self.0.as_ptr() as *const u8)
                    .add(4 * (full_len / 4))
                    .cast_array::<3>();
                #[allow(unnecessary_transmutes)]
                state.write(&elem_ptr.read());
            },
            _ => unsafe { unreachable_unchecked() },
        }
    }
}
