use std::fmt::Debug;
use std::marker::PhantomData;
use std::mem::{self, MaybeUninit};

pub struct StackVec<const N: usize, T> {
    buf: [MaybeUninit<T>; N],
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
            buf: [const { MaybeUninit::uninit() }; N],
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
