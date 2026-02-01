pub mod explo_vars;
pub mod get_infos;

pub enum MemoryView {
    Inline { ptr: *const u8, len: usize },
    Heap   { ptr: *const u8, len: usize },
}

pub trait MemoryInspectable {
    fn memory_view(&self) -> MemoryView;
}

macro_rules! impl_inline_memory {
    ($($t:ty),*) => {
        $(
            impl MemoryInspectable for $t {
                fn memory_view(&self) -> MemoryView {
                    MemoryView::Inline {
                        ptr: &self as *const _ as *const u8,
                        len: std::mem::size_of::<Self>(),
                    }
                }
            }
        )*
    };
}

impl_inline_memory!(
    i8, i16, i32, i64, i128,
    u8, u16, u32, u64, u128,
    f32, f64,
    bool, char
);

impl MemoryInspectable for &str {
    fn memory_view(&self) -> MemoryView {
        MemoryView::Heap {
            ptr: self.as_ptr(),
            len: self.len(),
        }
    }
}

impl MemoryInspectable for String {
    fn memory_view(&self) -> MemoryView {
        MemoryView::Heap {
            ptr: self.as_ptr(),
            len: self.len(),
        }
    }
}

impl<T> MemoryInspectable for Vec<T> {
    fn memory_view(&self) -> MemoryView {
        MemoryView::Heap {
            ptr: self.as_ptr() as *const u8,
            len: self.len() * std::mem::size_of::<T>(),
        }
    }
}

impl<T> MemoryInspectable for &T {
    fn memory_view(&self) -> MemoryView {
        MemoryView::Inline {
            ptr: *self as *const _ as *const u8,
            len: std::mem::size_of::<T>(),
        }
    }
}

impl<T> MemoryInspectable for *const T {
    fn memory_view(&self) -> MemoryView {
        MemoryView::Inline {
            ptr: *self as *const u8,
            len: std::mem::size_of::<*const T>(),
        }
    }
}