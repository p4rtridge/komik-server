#[komik_derive::komik_service]
pub struct GreetService {}

impl GreetService {
    pub fn greeter(&self) {
        println!("hello world");
    }
}