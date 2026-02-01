pub fn get_type<T>(_: T) -> &'static str {
    std::any::type_name::<T>()
}

pub fn get_category<T>(_: T) -> &'static str {
    let category = std::any::type_name::<T>();

    if matches!(category, "i8" | "i16" | "i32" | "i64" | "i128" |
                           "u8" | "u16" | "u32" | "u64" | "u128" |
                           "f32" | "f64" | "bool" | "char" | "str") {
        return "Primitive";
    }
    
    if category.contains("String") || category == "&str" {
        return "String";
    }
    
    if category.starts_with('[') || category.starts_with('&') && category.contains('[') {
        return "Array/Slice";
    }
    
    if category.starts_with('(') {
        return "Tuple";
    }
    
    if category.contains("Vec<") {
        return "Vec";
    }
    
    if category.contains("Option<") {
        return "Option";
    }
    
    if category.contains("Result<") {
        return "Result";
    }
    
    "Struct/Enum"
}

pub fn try_decode_utf8(slice: &[u8]) -> (String, usize) {
    if slice.is_empty() {
        return ("...".into(), 1);
    }

    let first = slice[0];
    let width = match first {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF7 => 4,
        _ => 1,
    };

    if slice.len() < width {
        return ("...".into(), 1);
    }

    match std::str::from_utf8(&slice[..width]) {
        Ok(s) => {
            let ch = s.chars().next().unwrap();
            if ch.is_control() && ch != ' ' {
                return ("XXX".into(), width);
            }
            (ch.to_string(), width)
        }
        Err(_) => ("...".into(), 1),
    }
}

/*
Just me a reminder (rsrs):
Bits        Bytes       Hex     
8             1          2
16            2          4
32            4          8
64            8          16
128           16         32  
*/
pub fn memory_container(src_ptr: *const u8, len: usize) {
    let slice: &[u8] = unsafe {
        std::slice::from_raw_parts(src_ptr, len)
    };

    println!("     Address      | Hex | Dec |    Bin   | ASCII | UTF-8");
    print!("----------------------------------------------------------");

    let mut index = 0;
    while index < slice.len() {
        let byte = slice[index];

        let addr = src_ptr as usize + index ;
        let hex = format!("{:02x}", byte);
        let dec = format!("{:03}", byte);
        let bin = format!("{:08b}", byte);
        let (utf8, consumed) = try_decode_utf8(&slice[index..]);
        let ascii = if byte.is_ascii_control() {
            // Control Caracthers 
            match byte {
                0   => "NUL",
                1   => "SOH",
                2   => "STX",
                3   => "ETX",
                4   => "EOT",
                5   => "ENQ",
                6   => "ACK",
                7   => "BEL",
                8   => "BS ",
                9   => "HT ",
                10  => "LF ",
                11  => "VT ",
                12  => "FF ",
                13  => "CR ",
                14  => "SO ",
                15  => "SI ",
                16  => "DLE",
                17  => "DC1",
                18  => "DC2",
                19  => "DC3",
                20  => "DC4",
                21  => "NAK",
                22  => "SYN",
                23  => "ETB",
                24  => "CAN",
                25  => "EM ",
                26  => "SUB",
                27  => "ESC",
                28  => "FS ",
                29  => "GS ",
                30  => "RS ",
                31  => "US ",
                32  => "SPC",
                127 => "DEL",
                _   => "...",
            }.to_string()
        } else if byte.is_ascii() {
            format!(" {} ", byte as char)
        } else {
            "...".to_string()
        };

        println!();
        println!(" {:016x} | {}  | {} | {} | {}   | {}", addr, hex, dec, bin, ascii, utf8);
        println!();

        index += consumed;

    }

}