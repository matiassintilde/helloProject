fn main() {
    let logical: bool = true; //boolean
    let x: i32 = -42; // Signed interger
    let _x = -42i32 ;// suffix annotation
    let y: u64 = 100; // Unsigned Interger
    let _a_float = 
    println!("Boolean: {}", logical);
    println!("Signed Interger: {}", x);
    println!("Signed Interger suffix: {}", _x);
    println!("Unsigned Interger {}", y);

    // All variables are constant unless mut is added
    //x = x + 1;
    //^^^^^^^^^ cannot assign twice to immutable variable
    let  mut _y = 2;
    println!("_y variable initial value: {}", _y);
    _y = _y * 123;
    println!("New value: {}", _y); 

    // Array signature consists of Type T and length as [T; length].

    // THIS will fail because n is inmutable but is still a runtim variable
    // let n = 2;
    // let array: [f32; n] = [0., 1.5];
    // [f32;n] is a type so it needs to be available at compile time
    
    // for this usize is used
    const N:usize = 3;
    let array:[i32;N] = [1,2,3];
    // println!("Array: {}", array);
    // This fails `[i32; 3]` cannot be formatted with the default formatter
    // = note: in format strings you may be able to use `{:?}` (or {:#?} for pretty-print) instead
    println!("Array reprsentation: {:?}", array);
    println!("Array pretty representation: {:#?}", array);
}
