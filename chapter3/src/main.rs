use std::io;

fn main() {
  let mut x: u32 = 5;
  println!("The value of x is: {x}");
  x = 6;
  println!("The value of x is: {x}");
  const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

  let x = 5;
  let x = x+1;
  {
    let x = x * 2;
    println!("The value of x in the inner scope is: {x}");
  }
  println!("The value of x is: {x}");

  let c = 'z'; // chars are specified with single quotation marks
  let tup: (i32, f64, u8) = (500, 6.4, 1);
  let (v, y, z) = tup; // destructuring a tuple
  println!("The value of y is: {y}");
  // accessing a tuples element
  let one = tup.2;
  println!("{one}");

  let a: [i32; 4] = [1,2,3,4];
  println!("Array: {}", a[2]);
  // initialize an array of n elements of a particular sentinel
  let c = [3; 5];
  println!("First: {}, Second: {} ",c[0], c[1]);

  println!("Enter the array index");
  let mut index = String::new();
  io::stdin().read_line(&mut index).expect("Failed to read line!");
  let index: usize = index.trim().parse().expect("Index entered was not a number");
  let element = a[index];
  println!("The value of the element at index {index} is: {element}");
  
  // functions
  another_function(7);
}

fn another_function(x: i32) {
  println!("Another function.");
  println!("The value of x is: {x}");
  if x == 5 {
    println!("You entered the magic number: {x}");
  } else if x % 2 == 0 {
    println!("Ohh, you entered an even number: {x}");
  } else {
    println!("Hmm...");
  }

  let y = {
    let z = x;
    z+1
  };
  println!("The value of y is: {y}");
  let five = five();
  println!("Five: {}", five);
  condition(true);
}

fn condition(cond: bool)-> () {
  let number = if cond {5} else {6};
  println!("number: {number}");
}

fn five() -> u8 {
  5
}

fn infinite_loop() {
  loop {
    println!("again!");
  }
}

fn counter_loop(count: u32) {
  let mut counter = 0;
  loop { 
    counter += 1;
    if counter == count {
      break;
    }
    println!("Count: {counter}");
  }
}

fn loop_label() {
  let mut count = 0;
  'counting_up: loop {
    println!("count ={count}");
    let mut remaining = 10;
    loop {
      println!("remaining = {remaining}");
      if remaining == 9 {break;}
      if count == 2 {break 'counting_up;}
      remaining-=1;
    }
    count+=1;
  }
  println!("End count = {count}");
}

fn while_loop() {
  let mut number = 3;
  while number != 0 {
    println!("{number}!");
    number-=1;
  }
  println("LIFTOFF!!!");
}

fn for_loop() {
  let a = [10, 9, 8, 7, 6, 5, 4, 3, 2, 1];
  for element in a { println!("Countdown: {element}"); } 
}

fn main() {
  for number in (1..4).rev() {println!("{number}!");}
  println!("LIFTOFF!!");
}