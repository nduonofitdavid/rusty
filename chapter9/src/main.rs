// rust has two types of errors, the ones that cause the program to crash and stop execution, and the ones that can be handled using 
// Result<T, E> 
// In order for you to see the function callstack, you set the RUST_BACKTRACT environment variable to 1. Thhis will enable you see the steps that
// led up to the failure.
// a backtract is a list of all the functions that have been called to get to a particular point. 
// Result is an enum 
// enum Result<T, E> {
//   Ok(T),
//   Err(E),
// }
// Ok is returned when the program executes without an error, and then Err is returned when there is an error.
use std::fs::File;

fn main() {
  // panic!("Hello, world!");
  // beyond();
  let greeting_file_result = File::open("hello.txt");
  let gretting_file = match greeting_file_result {
    Ok(file) => file,
    Err(error) => match error.kind() {
      ErrorKind::NotFound => match File::create("hello.txt") {
        Ok(fc) => fc,
        Err(e) => panic!("Error creating file: {e:?}"),
      },
      _ => panic!("Problem openning file: {error:?}")
    },
  };
}

fn beyond() {
  let container = vec![1,2,3];
  container[99];
}