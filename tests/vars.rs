use exmem::mem_var_detail;


/*
Avoid running is parallel and messing up the print output: 
    cargo test -- --nocapture --test-threads=1
*/

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn str_viewer() {
        let my_var = "Hello Rust 🦀";
        println!("\n -------------------- Test var &str -------------------- \n");
        mem_var_detail!(&my_var);
        println!();
    }

    // #[test]
    // fn f32_viewer() {
    //     let my_f32: f32 = 3.14;
    //     println!("\n -------------------- Test var f32 -------------------- \n");
    //     mem_var_detail!(&my_f32);
    //     println!();
    // }

    // #[test]
    // fn pointer_viewer() {
    //     let my_pointer: *const u8 = &68;
    //     println!("\n -------------------- Test var pointer -------------------- \n");
    //     mem_var_detail!(&my_pointer);
    //     println!();
    // }

    // #[test]
    // fn vec_viewer() {
    //     let mut my_vec = Vec::new();
    //     my_vec.push(1);
    //     my_vec.push(2);
    //     my_vec.push(3);

    //     println!("\n -------------------- Test var vec -------------------- \n");
    //     mem_var_detail!(&my_vec);

    //     println!();
    // }
}