// because vectors can only hold a single type, if we want to hold multiple types, we make use of enums
// we can define a vector of enums, where the enums can have many possible values. 
use std::collections::HashMap;

#[derive(Debug)]
enum Item {
  Int(i32),
  Float(f64),
  Text(String)
}

fn main() {
  // vectors
  let mut con: Vec<i32> = Vec::new();
  let con2 = vec![1,2,3,4];

  for i in con2.iter() {con.push(*i);}
  // for i in con.iter() {println!("{i}");}

  let third: &i32 = &con2[2];
  println!("{third}");

  let third2: Option<&i32> = con.get(2);
  match third2 {
    Some(third2) => println!("{third2}"),
    None => println!("There is no third value")
  }

  for i in &con {println!("{i}");}
  for i in &mut con { *i*=10; }
  for i in &con {println!("{i}");}

  let multi_type_vector: Vec<Item> = vec![Item::Int(6), Item::Float(0.91), Item::Text(String::from("Welcome home"))];
  for i in &multi_type_vector { println!("{i:?}");}

  // the string class
  let mut s = String::new();
  // we can convert an object that implements the display trait to a string by using the to_string method on it.
  let some_literal = "literal content".to_string();
  
  // in order to create a string from a string literal we can also use the from method
  let mut new_literal = String::from("literal content");
  new_literal.push_str(" haha!");
  // you can use the + operator or the format! macro to join two strings together. 
  let s1 = String::from("Watermelon");
  let s2 = String::from("Sugar");

  let s3 = s1 + &(" ".to_string()) + &s2;
  println!("{s3}");

  // we can easily achieve s3 using the format! macro
  let s4 = String::from("Peter");
  let s5 = String::from("Pan");
  let s6 = format!("{s4} {s5}");
  println!("{s6}");

  for c in s6.chars() {println!("{c}");}

  // hashmaps
  let mut scores: HashMap<String, i32> = HashMap::new();
  scores.insert(String::from("blue"), 10);
  scores.insert(String::from("red"), 30);
  scores.entry(String::from("yellow")).or_insert(50);

  let blue_team = String::from("blue");
  // since the get method returns Option<&V> we use the copied to cast it into a value and not a reference, and the unwrap_or to return 0 if the value has no entry.
  // we can use a regular match case to handle this better, for cases where the entry is 0, the current code will still return 0, so you have to use it with descretion
  let blue_score = scores.get(&blue_team).copied().unwrap_or(0);
  println!("{blue_score}");

  // we can loop over the items and destructure the values directly
  for (key, value) in scores { println!("key: {key}, value: {value}"); }

  let text = "hello wonderful wonderful world";
  let mut map = HashMap::new();
  for word in text.split_whitespace() {
    let count = map.entry(word).or_insert(0);
    *count+=1;
  }
  println!("{map:?}");
}

