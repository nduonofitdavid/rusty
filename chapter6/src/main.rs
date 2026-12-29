enum IpAddrKind {V4, V6}
enum IpAddr { V4(u8,u8,u8,u8), V6(String)} // puting values directly into the enum values

// we can define methods on enums
impl IpAddr {
  fn call(&self) {}
}

// rust does not have a NULL type so it uses Option<T> instead.
// rust has an Option<T> enum that is used to indicate possible null values.
// <T> means generic parameter meaning it can hold any data type.
// When we have a Some value, we know that the value is present, but when we have None, we treat it as null
// enum Option<T> {
//   None,
//   Some(T)
// }

#[derive(Debug)]
enum UsState {
  Alabama,
  Alaska,
}

enum Coin {
  Penny,
  Nickel,
  Dime,
  Quater(UsState)
}

fn value_in_cents(coin: Coin) -> u8 {
  match coin {
    Coin::Penny => 1,
    Coin::Nickel => 5,
    Coin::Dime => 10,
    Coin::Quater(state) => {
      println!("State quater from {state:?}");
      25
    }
  }
}

fn plus_one(x: Option<i32>) -> Option<i32> {
  match x {
    None => None,
    Some(i) => Some(i+1)
  }
}

fn main() {
  let _four = IpAddrKind::V4;
  let _six = IpAddrKind::V6;

  let _home = IpAddr::V4(127,0,0,1);
  let _loopback = IpAddr::V6(String::from("::1"));

  let five = Some(5);
  let six = plus_one(five);
  println!("Result: {six:?}");

  let coin = Coin::Nickel;
  let mut count = 0;
  if let Coin::Quater(state) = coin { println!("{state:?} Quater"); } else {count+=1}
  println!("The count is {count}");

}

fn route(_ip_kind: IpAddrKind) {}