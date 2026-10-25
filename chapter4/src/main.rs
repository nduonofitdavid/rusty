fn main() {
  println!("Hello, world!");

  let mut s = String::from("hello");
  s.push_str(", world!");
  println!("{s}");

  str_slice();
}

/**
Memory is requested from th memory allocator at runtime 
when you use the String type.

Memory is automatically returned when the variable that owns it
goes out of scope.

When two variables referencing the same memory go out of scope, it
causes a double freeze, which can lead to memory corruption, and security
vulnerabilities.

In other to avoid double frees, rust performs what is called a move,
where the earliest occuring variable is devalidated, when the second variable
comes into scope.

Once you assign a new value to a previously initialzed variable, rust automatically
frees up the memory used in the old variable.

You can perform deep copy on strings by using the clone method.

Stack that are stored on the stack are easy to copy.
*/

// fn double_free()->() {
//   let x = String::from("Water");
//   let y = x; // x is moved to y, and then x is invalidated.
//   println!("{x}");
// }

fn ow_fn() -> () {
  let s = String::from("hello");
  take_ownership(s); // since s was allocated on the heap, it is moved and invalidated
  let x = 5;
  makes_copy(x); // since x was allocated on the stack, it is copied, and its original left untouched
}

fn take_ownership(some_string: String) {println!("{some_string}");}
fn makes_copy(some_integer: i32) {println!("{some_integer}");}

// references
// references allow you to refer to some value without taking ownership of it.
// the act of creating a reference is called borrowing. 
fn invoker() {
  let s1 = String::from("hello");
  let len = calculate_length(&s1);
  println!("The length of '{s1}' is  {len}.")
}

fn calculate_length(s: &String) -> usize {return s.len()}
fn change(s: &mut String) {s.push_str(", world");} // mutable reference

// you cannot have multiple mutable references. although we can encapsulate it in a new scope
// you cannot have immutable refrences to a data, and then a mutable reference in the same scope.
// A reference's scope starts from where it is introduced and continues through the last time that reference is used.

// Slice types
// idiomatic functions do not need to take ownership of their arguments unless the need to
// a string slice is a reference to a contiguous sequence of elements of a String.
// literals are string slices.
fn str_slice() {
  let s = String::from("Hello, world!");
  let hello = &s[0..5];
  let world = &s[7..12];
  println!("{hello}");
  println!("{world}");

  let s = "Hello, world!"; // s here is a string literal, it is immutable, it is of type &str
}

fn first_words(s: &str) -> &str {
  let bytes = s.as_bytes();
  for (i, &item) in bytes.iter().enumerate() {
    if item == b' ' {
      return &s[..i];
    }
  }
  &s[..]
}