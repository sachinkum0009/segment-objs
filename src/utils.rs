use crate::base::Base;

pub struct Util {
    name: String,
}

impl Base for Util {
    fn summarize(&self) -> String {
        String::from("Hello World")
    }
    fn summon(&self) {
        println!("ok");
    }
}

impl Util {
    pub fn new(name: String) -> Self {
        Util { name: name }
    }
    /// do something func
    /// it print a hello from message
    pub fn do_something(&self) {
        println!("hello from {}", self.name);
    }
}

struct People {}

impl People {
    fn do_something() {
        println!("I am doing something");
    }
}

struct Student {
    people: People,
}
