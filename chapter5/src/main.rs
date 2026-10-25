#[derive(Debug)]
struct User {
  active: bool,
  username: String,
  email: String,
  sign_in_count: u64,
}

// tuple structs
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// unit struct
struct AlwaysEqual;

#[derive(Debug)]
struct Rectangle {
  width: u32,
  height: u32,
}

// implementing methods for structs.
impl Rectangle { 
  fn area(&self) -> u32 { self.width * self.height } 
  fn can_hold(&self, rect2: &Rectangle)-> bool {return self.width < rect2.width && rect2.height < self.height }
  fn square(size: u32) -> Self { Self {width: size, height: size} }
} 

fn main() {
  let mut user1 = User {active: true, username: String::from("peter"), email: String::from("peter@mail.com"), sign_in_count: 1,};
  println!("{0}", user1.email);

  user1.email = String::from("pete@mail.com");
  println!("{0}", user1.email);

  // struct update syntax
  // a move is performed for heap values that are not replaced.
  let user2 = User {email: String::from("petemar@email.com"), ..user1};

  // tuple structs
  let black = Color(0,0,0);
  let origin = Point(0,0,0);
  // destructuring tuple structs
  let Point(x,y,z) = origin;

  // unit struct
  let subject = AlwaysEqual;

  let rect1 = Rectangle {width: 30, height: 30};
  println!("{}", area_struct(&rect1));

  println!("{rect1:?}");
  println!("Easier to read debug: {rect1:#?}");
  dbg!(&rect1);

  println!("Using the rectangle method: {}", rect1.area());
  let square = Rectangle::square(4);
  println!("{}", square.area());
}

fn build_user(email: String, username: String) -> User {
  User {active: true, username, email, sign_in_count: 1,} 
}

fn area_tuple(dimensions: (u32, u32)) -> u32 { dimensions.0 * dimensions.1 }

fn area_struct(rectangle: &Rectangle) -> u32 { rectangle.width * rectangle.height }

/*
Structs are allowed to store references to other types, this can be implemented through the use of lifetimes, lifetimes allow that data to exist during the lifetime of that struct.
We can print a struct in debug mode by adding :? to the println! call e.g println!("{rect:?}")
# is used to represent a trait.
we can also debug using the dbg! macro, but it takes ownership of its input, except it is passed as a reference.
rust makes use of automatic referencing and dereferencing, 
All functions defined within an impl block are called associated functions because they're associated with the type named after the impl.
association functions that dont take self as an argument exist, they dont need an isntance of the struct to function. They are usually used to create instances of the struct
*/