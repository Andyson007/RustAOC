use std::{
    mem::{self, MaybeUninit},
    simd::{
        Select,
        cmp::{SimdOrd, SimdPartialOrd},
        i64x8,
    },
};

#[repr(align(8))]
struct Aligned([i64; 64]);
pub struct Queue<T> {
    keys: Aligned,
    values: [MaybeUninit<T>; 64],
    len: usize,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Self {
            keys: Aligned([i64::MAX; 64]),
            values: [const { MaybeUninit::uninit() }; 64],
            len: 0,
        }
    }

    pub fn push(&mut self, key: u64, data: T) {
        assert!(self.len < 64);
        self.keys.0[self.len] = key as i64;
        self.values[self.len].write(data);
        self.len += 1;
    }

    #[cfg(feature = "assume_unique")]
    pub fn pop(&mut self) -> Option<(u64, T)> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        let ret_key = mem::replace(&mut self.keys.0[self.len], i64::MAX);
        let ret_val = unsafe {
            mem::replace(&mut self.values[self.len], MaybeUninit::uninit()).assume_init()
        };
        Some((ret_key as u64, ret_val))
    }
    #[cfg(not(feature = "assume_unique"))]
    pub fn pop(&mut self) -> Option<(u64, T)> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        let min_pos = argmin(&self.keys.0[..self.len]);
        assert_ne!(self.keys.0[min_pos], i64::MAX);
        self.keys.0.swap(min_pos, self.len);
        let ret_key = mem::replace(&mut self.keys.0[self.len], i64::MAX);
        self.values.swap(min_pos, self.len);
        let ret_val = unsafe {
            mem::replace(&mut self.values[self.len], MaybeUninit::uninit()).assume_init()
        };
        Some((ret_key as u64, ret_val))
    }
}

#[unsafe(no_mangle)]
fn argmin(arr: &[i64]) -> usize {
    let mut cur = i64x8::from_array([0, 1, 2, 3, 4, 5, 6, 7]);
    let mut min = i64x8::splat(i64::MIN);
    let mut idx = i64x8::from_array([0, 1, 2, 3, 4, 5, 6, 7]);

    let eight = i64x8::splat(8);

    for i in (0..arr.len()).step_by(8) {
        let x = i64x8::load_or(&arr[i..], i64x8::splat(i64::MAX));
        let mask = min.simd_lt(x);
        idx = mask.select(idx, cur);
        min = min.simd_min(x);
        cur += eight;
    }

    // find the argmin in the "min" register and return its real index

    let minarr = min.as_array();
    let idx_arr = idx.as_array();

    idx_arr[minarr.iter().enumerate().min_by_key(|x| x.1).unwrap().0] as usize
}
