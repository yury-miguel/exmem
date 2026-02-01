#[macro_export]
macro_rules! mem_var_detail {
    ($var:expr) => {
        // Variable metadata
        println!("Name:         {}", stringify!($var));
        println!("Type:         {}", $crate::exp::get_infos::get_type($var));
        println!("Size:         {} bytes", std::mem::size_of_val($var));
        println!("Address:      {:016x}", &$var as *const _ as *const u8 as usize);
        
        // Memory Region
        match $crate::exp::MemoryInspectable::memory_view($var) {
            $crate::exp::MemoryView::Inline { ptr, len } => {
                println!("Location: Inline (stack or embedded)");

                // Variable scope struct
                $crate::exp::get_infos::memory_container(ptr, len);
            }
            $crate::exp::MemoryView::Heap { ptr, len } => {
                println!("Location: Heap-backed");

                // Variable scope struct
                $crate::exp::get_infos::memory_container(ptr, len);
            }
        }
        
    }
}