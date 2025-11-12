
 // ---------- 1. Basic scalar types ----------
 fn basic_types() {
     let b: bool = true;
     let i: i32  = -42;
     let u: u64  = 1_000;
     let f: f64  = 3.14;
     let c: char = 'ℤ';
     let s: &str = "hello";
     println!("basic_types: {b} {i} {u} {f} {c} {s}");
 }

 // ---------- 2. Enums ----------
 #[derive(Debug)]
 enum IpAddr {
     V4(u8, u8, u8, u8),
     V6(String),
 }

 fn enums_demo() {
     let home = IpAddr::V4(127, 0, 0, 1);
     let loopback = IpAddr::V6(String::from("::1"));
     println!("enums_demo: home={:?}, loopback={:?}", home, loopback);
 }

 // ---------- 3. Arrays (stack, fixed) ----------
 fn arrays_demo() {
     let arr: [i32; 3] = [1, 2, 3];
     println!("arrays_demo: arr[1] = {}", arr[1]);
 }

 // ---------- 4. Dynamic array allocation (Vec) ----------
 fn vec_demo() {
     let mut v: Vec<i32> = Vec::new();
     v.push(10);
     v.push(20);
     let third = v.get(2); // Option<&i32>
     println!("vec_demo: third = {:?}", third);
 }

 // ---------- 5. Functions ----------
 #[allow(dead_code)]
 fn add(a: i32, b: i32) -> i32 {
     a + b // tail expression
 }

 // ---------- 6. Structs ----------
 #[derive(Debug)]
 #[allow(dead_code)]
 struct User {
     name: String,
     age: u8,
 }

 impl User {
     fn new(name: String, age: u8) -> Self {
         User { name, age }
     }
 }

 fn structs_demo() {
     let u = User::new(String::from("Alice"), 30);
     println!("structs_demo: {:?}", u);
 }

 // ---------- 7. Conditions ----------
 fn conditions_demo() {
     let n = 15;

     // if / else if / else
     let desc = if n % 2 == 0 {
         "even"
     } else if n % 3 == 0 {
         "div-by-3"
     } else {
         "other"
     };
     println!("conditions_demo: {} is {}", n, desc);

     // match on enum
     let ip = IpAddr::V4(192, 168, 1, 1);
     match ip {
         IpAddr::V4(a, b, c, d) => println!("IPv4: {}.{}.{}.{}", a, b, c, d),
         IpAddr::V6(s)          => println!("IPv6: {}", s),
     }
 }

 // ---------- 8. Loops ----------
 fn loops_demo() {
     // 8a. loop with break
     let mut counter = 0;
     let result = loop {
         counter += 1;
         if counter == 5 {
             break counter * 2;
         }
     };
     println!("loops_demo: loop result = {}", result);

     // 8b. while
     let mut w = 3;
     while w != 0 {
         println!("while: {}", w);
         w -= 1;
     }

     // 8c. for (iterator)
     let arr = [10, 20, 30];
     for (idx, val) in arr.iter().enumerate() {
         println!("for: idx={} val={}", idx, val);
     }
 }

 // ---------- 9. Bit manipulation ----------
 fn bit_manipulation_demo() {
     let original: u64 = 0x12_34_56_78_9A_BC_DE_F0;

     // 9a. top (most-significant) byte → u8
     let top_byte = (original >> 56) as u8;
     println!("bit_manipulation: top_byte = 0x{:02X}", top_byte);

     // 9b. middle 48 bits (bits 8..56) → u64
     let middle_48 = (original >> 8) & 0x0000_FFFF_FFFF_FFFF;
     println!("bit_manipulation: middle_48 = 0x{:012X}", middle_48);

     // 9c. lowest 8 bits → u8
     let low_byte = original as u8; // truncation keeps low byte
     println!("bit_manipulation: low_byte = 0x{:02X}", low_byte);
 }

 // ---------- 10. Modify array via mutable reference ----------
 fn scale_array(arr: &mut [i32; 5], factor: i32) {
     for x in arr.iter_mut() {
         *x *= factor;
     }
 }

 fn scale_demo() {
     let mut data = [1, 2, 3, 4, 5];
     println!("scale_demo: before = {:?}", data);
     scale_array(&mut data, 10);
     println!("scale_demo: after  = {:?}", data);
 }

 // ---------- 11. Unit tests ----------
 #[cfg(test)]
 mod tests {
     use super::*;

     #[test]
     fn test_add() {
         assert_eq!(add(2, 3), 5);
     }

     #[test]
     fn test_user_age() {
         let u = User::new(String::from("Bob"), 25);
         assert_eq!(u.age, 25);
     }

     #[test]
     fn test_even() {
         let n = 4;
         assert!(n % 2 == 0);
     }

     #[test]
     fn test_bit_extractions() {
         let n: u64 = 0x12_34_56_78_9A_BC_DE_F0;
         assert_eq!((n >> 56) as u8, 0x12);
         assert_eq!((n >> 8) & 0x00FF_FFFF_FFFF_FFFF, 0x0012_3456_789A_BCDE);
         assert_eq!((n & 0xff)  as u8, 0xF0);
     }

     #[test]
     fn test_scale_array() {
         let mut a = [1, 2, 3, 4, 5];
         scale_array(&mut a, 3);
         assert_eq!(a, [3, 6, 9, 12, 15]);
     }
 }

 // ---------- 12. main ----------
 fn main() {
     basic_types();
     enums_demo();
     arrays_demo();
     vec_demo();
     structs_demo();
     conditions_demo();
     loops_demo();
     bit_manipulation_demo();
     scale_demo(); // NEW
 }
